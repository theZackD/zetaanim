use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

use crate::draw::genre;
use crate::{Canvas, Construction, Object, ObjectId, ObjectStyle, Origin, Scene, Timeline};

pub const FORMAT_VERSION: u32 = 1;
pub const MAX_EXPR_DEPTH: usize = 50;
const RON_RECURSION_LIMIT: usize = 6 * MAX_EXPR_DEPTH + 50;
pub(super) const ID_LIMIT: u64 = 1 << 53;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneFile {
    version: u32,
    next_id: u64,
    canvas: Canvas,
    active_camera: Option<ObjectId>,
    objects: Vec<ObjectEntry>,
    timeline: Timeline,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectEntry {
    id: ObjectId,
    name: String,
    origin: Origin,
    construction: Construction,
    style: ObjectStyle,
}

#[derive(Deserialize)]
struct FileVersion {
    version: u32,
}

impl Scene {
    fn largest_id(&self) -> Option<u64> {
        let mut max_id: Option<u64> = None;
        for (id, object) in &self.objects {
            let deps = object.construction.dependencies();
            for dep in deps {
                max_id = max_id.max(Some(dep.0))
            }
            max_id = max_id.max(Some(id.0))
        }

        for step in &self.timeline.steps {
            for animation in &step.animations {
                max_id = max_id.max(Some(animation.object.0))
            }
        }

        if let Some(camera) = self.active_camera {
            max_id = max_id.max(Some(camera.0))
        }

        max_id
    }

    fn check_ids(&self) -> io::Result<()> {
        if let Some(id) = self.largest_id()
            && id >= ID_LIMIT
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Scene contains a large id: {}", id),
            ));
        }

        if self.next_id > ID_LIMIT {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Scene next_id too large: {}", self.next_id),
            ));
        }

        Ok(())
    }

    pub fn to_zl(&self) -> io::Result<String> {
        self.check_ids()?;
        let mut scene_file = SceneFile {
            version: FORMAT_VERSION,
            next_id: self.next_id,
            canvas: self.canvas,
            active_camera: self.active_camera,
            objects: Vec::new(),
            timeline: self.timeline.clone(),
        };

        for id in &self.order {
            let object = &self.objects[id];
            let dep = object.construction.depth();
            if dep > MAX_EXPR_DEPTH {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "{} has a very deep construction. with depth: {}. Depth can't be larger than {}",
                        object.name, dep, MAX_EXPR_DEPTH
                    ),
                ));
            }

            scene_file.objects.push(ObjectEntry {
                id: *id,
                name: object.name.clone(),
                origin: object.origin.clone(),
                construction: object.construction.clone(),
                style: object.style,
            });
        }

        ron::Options::default()
            .with_recursion_limit(RON_RECURSION_LIMIT)
            .to_string_pretty(&scene_file, ron::ser::PrettyConfig::default())
            .map_err(|e| io::Error::new(ErrorKind::InvalidData, format!("{}", e)))
    }

    pub fn from_zl(text: &str) -> io::Result<Scene> {
        let options = ron::Options::default().with_recursion_limit(RON_RECURSION_LIMIT);
        let version: FileVersion = options.from_str(text).map_err(ron_error)?;

        if version.version > FORMAT_VERSION {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "The file format you're using is FORMAT {}, this version of ZetaAnim can read up to FORMAT {}\nPlease download the latest version of ZetaAnim on the official page.",
                    version.version, FORMAT_VERSION
                ),
            ));
        }

        let scene_file: SceneFile = options.from_str(text).map_err(ron_error)?;

        let mut objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
        let mut order: Vec<ObjectId> = Vec::new();

        for entry in scene_file.objects {
            order.push(entry.id);
            let depth = entry.construction.depth();
            if depth > MAX_EXPR_DEPTH {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "{} has a very deep construction. with depth: {}. Depth can't be larger than {}",
                        entry.name, depth, MAX_EXPR_DEPTH
                    ),
                ));
            }

            if objects
                .insert(
                    entry.id,
                    Object {
                        name: entry.name,
                        origin: entry.origin,
                        construction: entry.construction,
                        style: entry.style,
                    },
                )
                .is_some()
            {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Object id {} used twice", entry.id.0),
                ));
            };
        }

        if version.version < 1 {
            order.sort_by_key(|id| (genre(&objects[id]), *id));
        }
        let mut scene = Scene {
            next_id: scene_file.next_id,
            objects,
            order,
            canvas: scene_file.canvas,
            active_camera: scene_file.active_camera,
            timeline: scene_file.timeline,
        };

        scene.check_ids()?;

        if let Some(max) = scene.largest_id()
            && scene.next_id <= max
        {
            scene.next_id = max + 1
        }

        Ok(scene)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let text = self.to_zl()?;
        let mut part = path.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);

        let result = (|| {
            let mut file = File::create(&part)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
            fs::rename(&part, path)
        })();

        if result.is_err() {
            let _ = fs::remove_file(&part);
        }

        result.map_err(|e| io::Error::new(e.kind(), format!("cannot save {}: {e}", path.display())))
    }

    pub fn load(path: &Path) -> io::Result<Scene> {
        let text = fs::read_to_string(path).map_err(|e| {
            io::Error::new(e.kind(), format!("cannot read {}: {e}", path.display()))
        })?;
        Scene::from_zl(&text)
            .map_err(|e| io::Error::new(e.kind(), format!("cannot read {}: {e}", path.display())))
    }
}

fn ron_error(error: ron::error::SpannedError) -> io::Error {
    if matches!(error.code, ron::Error::ExceededRecursionLimit) {
        io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "{}: very deep construction. Depth can't be larger than {}",
                error.span, MAX_EXPR_DEPTH
            ),
        )
    } else {
        io::Error::new(ErrorKind::InvalidData, error)
    }
}

#[cfg(test)]
mod tests;
