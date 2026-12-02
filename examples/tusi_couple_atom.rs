mod common;

use std::io;

use common::{
    save_and_export,
    tusi::{INNER_RADIUS, Tusi, tusi_scene},
};
use zl_scene::Scene;

pub fn tusi_couple_atom_scene() -> Scene {
    tusi_scene(&Tusi {
        point_count: 3,
        point_distance: INNER_RADIUS / 2.0,
        nucleus: true,
        turns: 2,
    })
}

fn main() -> io::Result<()> {
    save_and_export(&tusi_couple_atom_scene(), "tusi_couple_atom")
}
