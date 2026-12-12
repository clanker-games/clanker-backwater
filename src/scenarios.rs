//! Where the game starts (`start` in `tuning.toml`) and who comes into the
//! clearing while it runs.
//!
//! - `hunt`: a hunt, from the launch prep picked: the animals the part of the
//!   day has out (`daytime.rs`, M6), at the clearing's spawns, a bedded deer
//!   in the brush, the hunter stepping off the boat. What prep launches.
//! - `clearing`: the hunter at the map's start, the deer, the hog and the gator
//!   at their spawns, and a new deer or hog walking in through the woods, far
//!   from the hunter, whenever the clearing is short of one. The game. A gator
//!   killed is not replaced.
//! - `deer`: the hunter and one deer, grazing 45 yards east. For tuning a stalk.
//! - `hog`: the hunter and one hog, rooting 45 yards east. For tuning a fight.
//! - `gator`: the hunter at the end of the dock and the gator under the water
//!   about 30 yards off. For tuning the gator.
//! - `pond`: the hunter west of the pond, two deer grazing between the hunter
//!   and the water, and the gator in it. For the chain of a shot, deer in
//!   flight through the shallows, and the gator woken by their splashing.
//! - `rabbit`: the hunter, a rabbit nibbling 30 yards east and a deer 8 yards
//!   past it. For the rabbit, and the chain of its bolting putting the deer up.
//! - `scent`: the hunter, a deer grazing 30 yards downwind and a hog rooting 38
//!   yards downwind and to one side, in the wind the tuning gives. For tuning
//!   the scent: stand still and watch the noses (`show_rings` draws the plume).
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
    pub gators: u32,
    pub rabbits: u32,
    /// Whether a new animal comes in for one that died or left, and the seconds
    /// between arrivals.
    pub refill: bool,
    pub arrive_every: f32,
    /// Yards from the hunter, at least, that a new animal comes in.
    pub arrive_away: f32,
}

/// The names `start` may take.
pub const NAMES: [&str; 9] = [
    "hunt", "clearing", "deer", "hog", "gator", "pond", "rabbit", "scent", "empty",
];

/// The middle of a cell of the map.
fn cell_middle(world: &World, col: u32, row: u32) -> Vec2 {
    world.map.cell_rect(Cell::new(col, row)).center()
}

/// The gator's place in the pond, from the map's spawn.
fn gator_home(world: &World) -> Vec2 {
    match world.map.spawns_of("gator").next() {
        Some(cell) => world.map.cell_rect(cell).center(),
        None => world.map_rect().center(),
    }
}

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
        "hunt" | "clearing" => {
            if name == "hunt" {
                let launch = world.launch;
                world.hunter.place(launch);
                let angle = world
                    .region
                    .launches()
                    .get(world.launch_index)
                    .map_or(0.0, |launch| launch.angle);
                world.hunter.aim = angle;
            }
            // Who is out: the part of the day's counts in a hunt (M6), the
            // clearing's own in the `clearing` scenario.
            let out = crate::daytime::out(world);
            for (species, spawn) in [
                (Species::Deer, "deer"),
                (Species::Hog, "hog"),
                (Species::Gator, "gator"),
                (Species::Rabbit, "rabbit"),
                (Species::Cottonmouth, "snake"),
                (Species::Turtle, "turtle"),
            ] {
                let want = out.of(species) as usize;
                let row = world.row(species);
                let spawns: Vec<Cell> = world.map.spawns_of(spawn).collect();
                for i in 0..want {
                    // A bedded animal lies up in the brush; past the map's
                    // spawns the rest graze somewhere in the open, the snake
                    // and the turtle by the water. A gator past the map's
                    // spawns is not put down.
                    let at = if row.bedded {
                        haunt(world, species)
                    } else if let Some(cell) = spawns.get(i) {
                        Some(world.map.cell_rect(*cell).center())
                    } else if species == Species::Gator {
                        None
                    } else {
                        haunt(world, species)
                    };
                    if let Some(at) = at {
                        add(world, species, at);
                    }
                }
            }
        }
        "rabbit" => {
            let index = add(world, Species::Rabbit, start + vec2(yd(30.0), 0.0));
            world.animals[index].heading = std::f32::consts::PI;
            let index = add(world, Species::Deer, start + vec2(yd(38.0), 0.0));
            world.animals[index].heading = std::f32::consts::PI;
        }
        "scent" => {
            let blow = world.wind.blow();
            let side = blow.perpendicular();
            let deer = start + blow * yd(30.0);
            let hog = start + (blow * 0.97 + side * 0.24) * yd(38.0);
            for (species, at) in [(Species::Deer, deer), (Species::Hog, hog)] {
                let index = add(world, species, at);
                let animal = &mut world.animals[index];
                animal.heading = (start - at).angle();
            }
        }
        "gator" => {
            let dock_end = cell_middle(world, 43, 24);
            world.hunter.place(dock_end);
            add(world, Species::Gator, gator_home(world));
        }
        "pond" => {
            world.hunter.place(cell_middle(world, 24, 27));
            for (col, row) in [(35, 27), (34, 28)] {
                let at = cell_middle(world, col, row);
                let index = add(world, Species::Deer, at);
                world.animals[index].heading = 0.0;
            }
            add(world, Species::Gator, gator_home(world));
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

/// Adds an animal grazing at `at`, facing a random way; its index. In a hunt,
/// it is enraged if the region has it so there (M7).
pub fn add(world: &mut World, species: Species, at: Vec2) -> usize {
    let id = world.ids.next_id();
    let heading = world
        .rng
        .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
    let enraged = crate::regions::enraged(world, species, at);
    let mut row = world.row(species);
    if enraged {
        world.tuning.enraged.apply(&mut row);
    }
    let row = &row;
    let mut animal = Animal::new(id, species, at, heading, row);
    animal.enraged = enraged;
    animal.head_in = steps(world.rng.range_f32(row.graze[0], row.graze[1]));
    world.animals.push(animal);
    world.animals.len() - 1
}

/// In the clearing, a new animal now and then for one that died or left: it
/// comes in through the woods at the map's edge, far from the hunter, and walks
/// in to graze.
pub fn refill(world: &mut World, events: &mut Vec<Event>) {
    let filled = matches!(world.scenario.as_str(), "hunt" | "clearing");
    if !filled || !world.tuning.clearing.refill {
        return;
    }
    let count = |species: Species| {
        world
            .animals
            .iter()
            .filter(|animal| animal.species == species && animal.alive())
            .count() as u32
    };
    let out = crate::daytime::out(world);
    let short = if count(Species::Hog) < out.hogs {
        Species::Hog
    } else if count(Species::Deer) < out.deer {
        Species::Deer
    } else if count(Species::Rabbit) < out.rabbits {
        Species::Rabbit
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
        let Some(goal) = haunt(world, short) else {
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

/// Where an animal of a species goes to be, picked at random: a stand of trees
/// or a brush cell for one bedded by the time of day (M6), a grass cell for any
/// other.
fn haunt(world: &mut World, species: Species) -> Option<Vec2> {
    match species {
        Species::Turtle => return cell_of(world, "shallows"),
        Species::Cottonmouth => {
            return cell_of(world, "mud").or_else(|| cell_of(world, "shallows"));
        }
        _ => {}
    }
    if world.row(species).bedded {
        // Some lie up deep in a stand of trees, out of sight (cover.rs).
        let stands = crate::cover::stands(&world.map, &world.tuning.cover);
        if !stands.is_empty() && world.rng.chance(world.tuning.cover.stand) {
            let cell = stands[world.rng.index(stands.len())];
            return Some(world.map.cell_rect(cell).center());
        }
        if let Some(at) = cell_of(world, "brush") {
            return Some(at);
        }
    }
    cell_of(world, "grass")
}

/// The middle of a cell of a kind, picked at random.
fn cell_of(world: &mut World, kind: &str) -> Option<Vec2> {
    let mut cells = Vec::new();
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            let cell = Cell::new(col, row);
            if world.map.kind(cell) == Some(kind) {
                cells.push(cell);
            }
        }
    }
    if cells.is_empty() {
        return None;
    }
    let cell = cells[world.rng.index(cells.len())];
    Some(world.map.cell_rect(cell).center())
}
