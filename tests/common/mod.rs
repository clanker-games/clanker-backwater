//! What the tests share: a world from a scenario, a step with its events, and
//! input that walks to a place or points the mouse at one.

#![allow(dead_code)]

use backwater::animals::{Animal, Species, State};
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, yd};
use engine::prelude::*;

/// The world of a scenario, seed 1, with no animals walking in, the shotgun
/// and the knife on `1` and `2`, as M1 and M2 had them, and a full wind from
/// the east that never shifts, no hit freeze and no shot view.
pub fn world(start: &str) -> World {
    world_with(start, |_| {})
}

/// The same with the tuning changed first.
pub fn world_with(start: &str, change: impl FnOnce(&mut Tuning)) -> World {
    let mut tuning = Tuning {
        start: start.to_string(),
        ..Tuning::default()
    };
    tuning.clearing.refill = false;
    tuning.hunt.loadout = [Weapon::Shotgun, Weapon::Knife];
    // A steady wind from the east, so the scent of a hunter coming from the
    // west, as the M1 to M3 tests do, blows away behind it.
    tuning.wind.random = false;
    tuning.wind.from = 90.0;
    tuning.wind.strength = 1.0;
    // No hit freeze (`impact.rs`): a test counts steps after a blow, and the
    // freeze would hold the world still for some of them. `tests/impact.rs`
    // turns it back on to test it.
    tuning.impact.freeze = 0.0;
    tuning.impact.freeze_kill = 0.0;
    // No shot view (`shot_view.rs`): a scoped rifle shot lands at once, as
    // the rifle's tests count on. `tests/shot_view.rs` turns it on.
    tuning.shot_view.on = false;
    change(&mut tuning);
    World::new(1, tuning)
}

/// One step, its events, and the per-step check.
pub fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    if let Err(problem) = world.check_invariants() {
        panic!("step {}: {problem}", world.tick);
    }
    if let Err(problem) = check_saves(world, &events) {
        panic!("step {}: {problem:?}", world.tick);
    }
    events
}

/// `n` steps of the same input, and every event.
pub fn hold(world: &mut World, input: Input, n: u32) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..n {
        all.extend(step(world, input));
    }
    all
}

/// The pointer on a place in the world, as the canvas sees it.
pub fn pointer_at(world: &World, at: Vec2) -> Option<(i32, i32)> {
    let on = at - world.camera;
    Some((on.x.round() as i32, on.y.round() as i32))
}

/// Input that faces `at` and does nothing else.
pub fn face(world: &World, at: Vec2) -> Input {
    Input {
        pointer: pointer_at(world, at),
        ..Input::NONE
    }
}

/// Input that faces `at` and walks toward it, on the eight ways.
pub fn walk_to(world: &World, at: Vec2) -> Input {
    let to = at - world.hunter.pos();
    let mut input = face(world, at);
    input.right = to.x > 2.0;
    input.left = to.x < -2.0;
    input.down = to.y > 2.0;
    input.up = to.y < -2.0;
    input
}

/// The first animal of a species.
pub fn first(world: &World, species: Species) -> &Animal {
    world
        .animals
        .iter()
        .find(|animal| animal.species == species)
        .expect("an animal of the species")
}

pub fn first_mut(world: &mut World, species: Species) -> &mut Animal {
    world
        .animals
        .iter_mut()
        .find(|animal| animal.species == species)
        .expect("an animal of the species")
}

/// Yards between the hunter and an animal.
pub fn yards(world: &World, animal: &Animal) -> f32 {
    world.hunter.pos().distance(animal.pos) / yd(1.0)
}

/// Whether a point is in the view.
pub fn on_screen(world: &World, at: Vec2) -> bool {
    let (w, h) = World::CANVAS_SIZE;
    Rect::new(world.camera.x, world.camera.y, w as f32, h as f32).contains(at)
}

/// Keeps an animal grazing with its head where it is for a long while.
pub fn hold_head(animal: &mut Animal, down: bool) {
    animal.state = State::Graze;
    animal.head_down = down;
    animal.head_in = 60 * 600;
    animal.goal = None;
}

/// The hunter's place moved to `at`, and the view with it.
pub fn put_hunter(world: &mut World, at: Vec2) {
    world.hunter.place(at);
}

/// A new animal of a species at `at`, grazing with its head held as `down`
/// says; its id.
pub fn add_held(world: &mut World, species: Species, at: Vec2, down: bool) -> u32 {
    let index = backwater::scenarios::add(world, species, at);
    let animal = &mut world.animals[index];
    hold_head(animal, down);
    animal.id
}

pub fn animal_mut(world: &mut World, id: u32) -> &mut Animal {
    world
        .animals
        .iter_mut()
        .find(|animal| animal.id == id)
        .expect("the animal")
}
