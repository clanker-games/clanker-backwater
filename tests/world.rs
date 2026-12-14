//! The game as a whole: its assets, what a frame draws, the scenarios, and the
//! engine's checks: the same input gives the same game, a snapshot restores it,
//! and random input never breaks a per-step rule, such as a charge with no
//! warning shown first.

mod common;

use std::path::Path;

use backwater::animals::Species;
use backwater::scenarios::NAMES;
use backwater::terrain::Ground;
use backwater::{Tuning, World};
use common::*;
use engine::assets::check_folder;
use engine::prelude::*;

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn a_frame_draws_the_clearing_the_hunter_the_animals_and_the_hud() {
    let world = world("clearing");
    let mut list = DrawList::new();
    world.draw(&mut list);
    for tag in [
        "hunter", "deer", "hog", "health", "stamina", "weapon", "shell", "rep",
    ] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` drawn");
    }
    let frame = render(&world, Overlay::Off);
    let (w, h) = World::CANVAS_SIZE;
    assert_eq!((frame.width(), frame.height()), (w, h));
}

#[test]
fn every_scenario_builds_with_the_hunter_on_open_ground() {
    for name in NAMES {
        let world = world(name);
        let ground = Ground::at(&world.map, world.hunter.pos());
        assert!(
            !matches!(ground, Ground::Woods | Ground::Water),
            "{name}: the hunter on {ground:?}"
        );
        for animal in &world.animals {
            let ground = Ground::at(&world.map, animal.pos);
            let want = match animal.species {
                Species::Gator => Ground::Water,
                _ => Ground::Grass,
            };
            assert_eq!(ground, want, "{name}: {}", animal.id);
        }
        assert_eq!(world.check_invariants(), Ok(()), "{name}");
    }
}

#[test]
fn the_camera_follows_the_hunter_and_stays_on_the_map() {
    let mut world = world("empty");
    let area = world.map_rect();
    let (w, h) = World::CANVAS_SIZE;
    hold(
        &mut world,
        Input {
            left: true,
            up: true,
            a: true,
            ..Input::NONE
        },
        300,
    );
    assert!(world.camera.x >= area.x && world.camera.y >= area.y);
    assert!(on_screen(&world, world.hunter.pos()));
    hold(
        &mut world,
        Input {
            right: true,
            down: true,
            a: true,
            ..Input::NONE
        },
        600,
    );
    assert!(world.camera.x + w as f32 <= area.x + area.w);
    assert!(world.camera.y + h as f32 <= area.y + area.h);
    assert!(on_screen(&world, world.hunter.pos()));
}

fn run(script: &str) -> Run<World> {
    let script = Script::parse_inline(script).expect("a valid inline script");
    Run::<World>::new(3, Tuning::default(), script)
}

#[test]
fn the_same_input_plays_the_same_game_and_a_snapshot_restores_it() {
    let run = run(
        "wait:40 start down:60 right+a:90 mouse_left@500,100:2 wait:30 mouse_left@500,100:2 b:5 wait:120 2:1 left+mouse_right:200",
    );
    assert_eq!(check_per_step(&run), Ok(()));
    assert!(check_determinism(&run).is_ok());
    assert!(check_restore(&run).is_ok());
}

#[test]
fn random_input_never_breaks_a_rule() {
    let batch = Batch::<World> {
        seed: 7,
        runs: 12,
        frames: 1800,
        moves: false,
        start: BatchStart::Seed {
            tuning: Tuning::default(),
        },
    };
    let outcome = fuzz(&batch);
    if let Some(failure) = &outcome.failure {
        panic!("run {}: {}", failure.run, failure.failure);
    }
}

/// The same from the boat launch with the rifle in hand, so the scope, the bolt,
/// taking bodies and heading home are all in reach of random input.
#[test]
fn random_input_on_the_hunt_never_breaks_a_rule() {
    let batch = Batch::<World> {
        seed: 11,
        runs: 12,
        frames: 1800,
        moves: false,
        start: BatchStart::Seed {
            tuning: Tuning {
                start: "hunt".to_string(),
                ..Tuning::default()
            },
        },
    };
    let outcome = fuzz(&batch);
    if let Some(failure) = &outcome.failure {
        panic!("run {}: {}", failure.run, failure.failure);
    }
}

#[test]
fn the_clearing_brings_a_new_animal_in_through_the_woods_far_from_the_hunter() {
    let mut world = world_with("clearing", |tuning| tuning.clearing.refill = true);
    world
        .animals
        .retain(|animal| animal.species != backwater::animals::Species::Hog);
    let every = backwater::steps(world.tuning.clearing.arrive_every);
    let events = hold(&mut world, Input::NONE, every + 2);
    let arrived: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            backwater::Event::Arrived { animal, species } => Some((*animal, *species)),
            _ => None,
        })
        .collect();
    assert_eq!(arrived.len(), 1, "{arrived:?}");
    assert_eq!(arrived[0].1, backwater::animals::Species::Hog);
    let hog = world.animal(arrived[0].0).expect("the new hog");
    let away = yards(&world, hog);
    assert!(
        away >= world.tuning.clearing.arrive_away - 1.0,
        "{away} yards off"
    );
}

/// The sounds an event list plays, by name.
fn heard(events: &[backwater::Event]) -> Vec<&'static str> {
    events.iter().filter_map(World::sound).collect()
}

#[test]
fn every_sound_the_game_names_is_in_the_assets_and_every_asset_is_named() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
        .expect("lib.rs");
    // The names in `step_sound` and `Game::sound`, as the source writes them.
    let start = source.find("pub fn step_sound").expect("step_sound");
    let sound_fn = source.find("fn sound(event").expect("Game::sound");
    let end = source[sound_fn..].find("fn sound_at").expect("sound_at") + sound_fn;
    let mut named: Vec<&str> = Vec::new();
    for part in [
        &source[start
            ..start
                + source[start..]
                    .find(
                        "
}",
                    )
                    .expect("its end")],
        &source[sound_fn..end],
    ] {
        for piece in part.split('"').skip(1).step_by(2) {
            named.push(piece);
        }
    }
    // And the voices' and the background's, in `voices.rs`.
    let voices =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/voices.rs"))
            .expect("voices.rs");
    named.extend(voices.split('"').skip(1).step_by(2));
    named.sort();
    named.dedup();
    for name in &named {
        assert!(
            assets.sound(name).is_some(),
            "`{name}` is not in sounds.toml"
        );
    }
    for sound in assets.sounds() {
        assert!(
            named.contains(&sound.name.as_str()),
            "`{}` is in sounds.toml but no event plays it",
            sound.name
        );
    }
}

#[test]
fn the_hunter_s_steps_are_heard_softly_when_he_sneaks() {
    use backwater::hunter::Gait;
    let right = Input {
        right: true,
        ..Input::NONE
    };
    let mut world = world("empty");
    let walked = heard(&hold(&mut world, right, 60));
    assert!(
        walked.iter().filter(|s| **s == "step").count() >= 2,
        "{walked:?}"
    );

    let mut world = common::world("empty");
    let sneak = Input {
        shift: true,
        ..right
    };
    let sneaked = heard(&hold(&mut world, sneak, 60));
    assert!(sneaked.contains(&"step_soft"), "{sneaked:?}");
    assert!(!sneaked.contains(&"step"), "{sneaked:?}");

    // Each ground has its own step, and the sneak's is soft on all of them.
    let step = backwater::step_sound;
    assert_eq!(step(Gait::Walk, Ground::Shallows), "step_water");
    assert_eq!(step(Gait::Sprint, Ground::Mud), "step_mud");
    assert_eq!(step(Gait::Walk, Ground::Boardwalk), "step_wood");
    assert_eq!(step(Gait::Walk, Ground::Brush), "step_brush");
    assert_eq!(step(Gait::Sneak, Ground::Shallows), "step_soft");
}
