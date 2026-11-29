use serde::{Deserialize, Serialize};
use std::io::{self, ErrorKind};

use crate::{Camera, Canvas, Construction, ObjectId, ObjectStyle, Origin, Scene, Timeline};

pub const FORMAT_VERSION: u32 = 1;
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
}
