use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap, fs::{self, File}, io::{self, ErrorKind, Write}, path::{Path, PathBuf},
};

use crate::{Camera, Canvas, Construction, Object, ObjectId, ObjectStyle, Origin, Scene, Timeline};

pub const FORMAT_VERSION: u32 = 0;
pub const MAX_EXPR_DEPTH: usize = 50;
const RON_RECURSION_LIMIT: usize = 6 * MAX_EXPR_DEPTH + 50;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneFile {
    version: u32,
    next_id: u64,
    canvas: Canvas,
    camera: Camera,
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
    pub fn to_zl(&self) -> io::Result<String> {
        let mut scene_file = SceneFile {
            version: FORMAT_VERSION,
            next_id: self.next_id,
            canvas: self.canvas,
            camera: self.camera,
            objects: Vec::new(),
            timeline: self.timeline.clone(),
        };

        for (id, object) in &self.objects {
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
        let version: FileVersion = options
            .from_str(text)
            .map_err(|e| io::Error::new(ErrorKind::InvalidData, format!("{}", e)))?;

        if version.version > FORMAT_VERSION {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "The file format you're using is FORMAT {}, this version of ZetaAnim can read up to FORMAT {}\nPlease download the latest version of ZetaAnim on the official page.",
                    version.version, FORMAT_VERSION
                ),
            ));
        }

        let scene_file: SceneFile = options
            .from_str(text)
            .map_err(|e| io::Error::new(ErrorKind::InvalidData, format!("{}", e)))?;

        let mut objects: BTreeMap<ObjectId, Object> = BTreeMap::new();

        let mut max_id: Option<u64> = None;

        for entry in scene_file.objects {
            let depth = entry.construction.depth();
            let deps = entry.construction.dependencies();
            for dep in deps {
                max_id = max_id.max(Some(dep.0));
            }
            max_id = max_id.max(Some(entry.id.0));
            if depth > MAX_EXPR_DEPTH {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "{} has a very deep construction. with depth: {}. Depth can't be larger than {}",
                        entry.name, depth, MAX_EXPR_DEPTH
                    ),
                ));
            }

            if entry.id.0 == u64::MAX {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Object id: {} invalid", entry.id.0),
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

        for step in &scene_file.timeline.steps {
            for animation in &step.animations {
                max_id = max_id.max(Some(animation.object.0))
            }
        }

        if scene_file.next_id == u64::MAX {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid Scene Id: {}", scene_file.next_id),
            ));
        }

        if max_id == Some(u64::MAX) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Id reserved {}", u64::MAX),
            ));
        }

        let mut next_id = scene_file.next_id;
        if let Some(max) = max_id
            && next_id <= max
        {
            next_id = max + 1;
        }

        Ok(Scene {
            next_id,
            objects,
            canvas: scene_file.canvas,
            camera: scene_file.camera,
            timeline: scene_file.timeline,
        })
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

    pub fn load(path: &Path) -> io::Result<Scene>{
        
        let text = fs::read_to_string(path).map_err(|e| io::Error::new(e.kind(), format!("cannot read {}: {e}", path.display())))?;
        Scene::from_zl(&text).map_err(|e| io::Error::new(e.kind(), format!("cannot read {}: {e}", path.display())))
    }
}
