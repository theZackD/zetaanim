mod common;

use std::io;

use common::{
    save_and_export,
    tusi::{INNER_RADIUS, Tusi, tusi_scene},
};
use zl_scene::Scene;

pub fn tusi_couple_scene() -> Scene {
    tusi_scene(&Tusi {
        point_count: 6,
        point_distance: INNER_RADIUS,
        nucleus: false,
        turns: 1,
    })
}

fn main() -> io::Result<()> {
    save_and_export(&tusi_couple_scene(), "tusi_couple")
}
