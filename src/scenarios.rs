//! Where the game starts (`start` in `tuning.toml`) and who comes into the
//! clearing while it runs.
//!
//! - `clearing`: the hunter at the map's start, the deer and the hog at their
//!   spawns, and a new animal walking in through the woods, far from the
//!   hunter, whenever the clearing is short of one. M1's game.
//! - `deer`: the hunter and one deer, grazing 45 yards east. For tuning a stalk.
//! - `hog`: the hunter and one hog, rooting 45 yards east. For tuning a fight.
//! - `empty`: the hunter alone.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Animal, Species};
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClearingTuning {
    /// How many of each the clearing holds.
    pub deer: u32,
    pub hogs: u32,
    /// Whether a new animal comes in for one that died or left, and the seconds
    /// between arrivals.
    pub refill: bool,
    pub arrive_every: f32,
    /// Yards from the hunter, at least, that a new animal comes in.
    pub arrive_away: f32,
}

/// The names `start` may take.
pub const NAMES: [&str; 4] = ["clearing", "deer", "hog", "empty"];

/// Builds the scenario `name`. Panics on a name it does not know, which the
/// tests catch.
pub fn build(world: &mut World, name: &str) {
    let start = world
        .map
        .spawns_of("start")
        .next()
        .map(|cell| world.map.cell_rect(cell).center());
    let start = start.unwrap_or_else(|| world.map_rect().center());
    world.hunter.place(start);
    world.arrive_in = steps(world.tuning.clearing.arrive_every);
    match name {
        "clearing" => {
            let deer: Vec<Cell> = world.map.spawns_of("deer").collect();
            for cell in deer.into_iter().take(world.tuning.clearing.deer as usize) {
                let at = world.map.cell_rect(cell).center();
                add(world, Species::Deer, at);
            }
            let hogs: Vec<Cell> = world.map.spawns_of("hog").collect();
            for cell in hogs.into_iter().take(world.tuning.clearing.hogs as usize) {
                let at = world.map.cell_rect(cell).center();
                add(world, Species::Hog, at);
            }
        }
        "deer" => {
            let index = add(world, Species::Deer, start + vec2(yd(45.0), 0.0));
            world.animals[index].heading = std::f32::consts::PI;
        }
        "hog" => {
            let index = add(world, Species::Hog, start + vec2(yd(45.0), 0.0));
            world.animals[index].heading = std::f32::consts::PI;
        }
        "empty" => {}
        _ => panic!(
            "no scenario `{name}`; the scenarios are {}",
            NAMES.join(", ")
        ),
    }
}

/// Adds an animal grazing at `at`, facing a random way; its index.
pub fn add(world: &mut World, species: Species, at: Vec2) -> usize {
    let id = world.ids.next_id();
    let heading = world
        .rng
        .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
    let row = world.tuning.species.of(species);
    let mut animal = Animal::new(id, species, at, heading, row);
    animal.head_in = steps(world.rng.range_f32(row.graze[0], row.graze[1]));
    world.animals.push(animal);
    world.animals.len() - 1
}

/// In the clearing, a new animal now and then for one that died or left: it
/// comes in through the woods at the map's edge, far from the hunter, and walks
/// in to graze.
pub fn refill(world: &mut World, events: &mut Vec<Event>) {
    if world.tuning.start != "clearing" || !world.tuning.clearing.refill {
        return;
    }
    let count = |species: Species| {
        world
            .animals
            .iter()
            .filter(|animal| animal.species == species && animal.alive())
            .count() as u32
    };
    let short = if count(Species::Hog) < world.tuning.clearing.hogs {
        Species::Hog
    } else if count(Species::Deer) < world.tuning.clearing.deer {
        Species::Deer
    } else {
        world.arrive_in = steps(world.tuning.clearing.arrive_every);
        return;
    };
    if world.arrive_in > 0 {
        world.arrive_in -= 1;
        return;
    }
    let area = world.map_rect();
    let inset = 8.0;
    let hunter = world.hunter.pos();
    // A few tries at a place on the edge far enough from the hunter.
    for _ in 0..8 {
        let along = world.rng.f32();
        let at = match world.rng.index(4) {
            0 => vec2(area.x + inset, area.y + area.h * along),
            1 => vec2(area.x + area.w - inset, area.y + area.h * along),
            2 => vec2(area.x + area.w * along, area.y + inset),
            _ => vec2(area.x + area.w * along, area.y + area.h - inset),
        };
        let at = vec2(
            at.x.clamp(area.x + inset, area.x + area.w - inset),
            at.y.clamp(area.y + inset, area.y + area.h - inset),
        );
        if at.distance(hunter) < yd(world.tuning.clearing.arrive_away) {
            continue;
        }
        let Some(goal) = meadow(world) else {
            return;
        };
        let index = add(world, short, at);
        let animal = &mut world.animals[index];
        animal.head_down = false;
        animal.goal = Some(goal);
        animal.heading = (goal - at).angle();
        events.push(Event::Arrived {
            animal: animal.id,
            species: short,
        });
        world.arrive_in = steps(world.tuning.clearing.arrive_every);
        return;
    }
}

/// A grass cell's middle, picked at random, to walk in to.
fn meadow(world: &mut World) -> Option<Vec2> {
    let mut grass = Vec::new();
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            let cell = Cell::new(col, row);
            if world.map.kind(cell) == Some("grass") {
                grass.push(cell);
            }
        }
    }
    if grass.is_empty() {
        return None;
    }
    let cell = grass[world.rng.index(grass.len())];
    Some(world.map.cell_rect(cell).center())
}
