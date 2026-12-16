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

/// The rifle's shot view on a deer, a hog and a gator, open, and a deer's
/// heart shot placed.
#[test]
#[ignore]
fn the_shot_view() {
    use backwater::shot_view::{self, Zone};
    for (scenario, species) in [
        ("deer", Species::Deer),
        ("hog", Species::Hog),
        ("gator", Species::Gator),
    ] {
        let mut world = world_with(scenario, |tuning| tuning.shot_view.on = true);
        let index = world
            .animals
            .iter()
            .position(|animal| animal.species == species)
            .expect("the animal");
        let muzzle = world.hunter.pos();
        shot_view::open(&mut world, index, muzzle, None);
        hold(&mut world, Input::NONE, 12);
        save(&world, &format!("shot_view_{}.png", species.name()));
        if species == Species::Deer {
            let mut next = world.shot_view.open.clone().expect("open");
            next.frame += 1;
            let at = shot_view::middle_of(&next, Zone::Vitals);
            let click = Input {
                mouse_left: true,
                pointer: Some((at.x as i32, at.y as i32)),
                ..Input::NONE
            };
            step(&mut world, click);
            hold(&mut world, Input::NONE, 6);
            save(&world, "shot_view_deer_placed.png");
            let n = backwater::steps(world.tuning.shot_view.linger) + 10;
            hold(&mut world, Input::NONE, n);
            save(&world, "shot_view_deer_after.png");
        }
    }
}
