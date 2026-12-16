//! Pictures of a fight, for a person to look at: not run by `cargo test`.
//! `PICTURES=dir cargo test --test pictures -- --ignored` writes them.

mod common;

use backwater::animals::Species;
use backwater::{World, yd};
use common::*;
use engine::prelude::*;

fn out(name: &str) -> Option<std::path::PathBuf> {
    let dir = std::env::var("PICTURES").ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(std::path::Path::new(&dir).join(name))
}

fn save(world: &World, name: &str) {
    if let Some(path) = out(name) {
        render(world, Overlay::Off)
            .write_png(path, 2)
            .expect("the picture writes");
    }
}

/// The shotgun into a hog eight yards east: the frames just after the shot.
#[test]
#[ignore]
fn a_shotgun_hit_on_a_hog() {
    let mut world = world("hog");
    let at = world.hunter.pos() + vec2(yd(8.0), 0.0);
    let hog = first_mut(&mut world, Species::Hog);
    hold_head(hog, true);
    hog.pos = at;
    let look = face(&world, at);
    hold(&mut world, look, 2);
    let fire = Input {
        mouse_left: true,
        ..face(&world, at)
    };
    step(&mut world, fire);
    for n in 1..=12 {
        if [1, 3, 8, 12].contains(&n) {
            save(&world, &format!("shotgun_hog_{n:02}.png"));
        }
        let look = face(&world, at);
        step(&mut world, look);
    }
}
