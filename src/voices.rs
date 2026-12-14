//! The animals' voices and the swamp's background: sounds only, which no
//! animal hears and nothing in the hunt answers.
//!
//! **A warning has one voice**, the same every time, so the player learns it
//! and acts on it: the hog's squeal as it squares up, the gator's hiss as it
//! squares up and its bellow as it lunges, the snake's hiss for the
//! cottonmouth and the turtle, the deer's alarm as it notices or runs, the
//! bird put up out of cover. The squeal and the gator's two always sound; the
//! rest not twice from one animal within `again` seconds.
//!
//! **An animal that is out calls now and then** from where it stands: a hog
//! grazing grunts about every `hog_idle` seconds, one of six grunts, and a gator
//! about every `gator_idle`, one of two bellows. Never one deep in cover, which
//! the rustle and the bird already give away, and never a voice with no animal
//! behind it, so a call heard is an animal there.
//!
//! **The background** plays a clip of the part of the day, picked at random,
//! every `ambient_gap` seconds, under everything: frogs and crickets at night,
//! cicadas at midday, birds and frogs at dawn and dusk. It has no place.
//!
//! The choices draw on the voices' own stream, seeded from the game's, so the
//! hunt's own chances are the same with them as without. The numbers are
//! `[voices]` in `tuning.toml`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Species, State};
use crate::daytime::Part;
use crate::{Event, World, steps};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoicesTuning {
    /// Seconds before one animal's voice sounds again, a warning's aside.
    pub again: f32,
    /// The mean seconds between a grazing hog's grunts, and a gator's bellows.
    pub hog_idle: f32,
    pub gator_idle: f32,
    /// Seconds from one background clip to the next, least and most.
    pub ambient_gap: [f32; 2],
    /// How hidden an animal may be and still call, 0 to 1 (`cover::hidden`).
    pub hidden: f32,
}

/// What the voices keep: their own random stream, when the next background
/// clip plays, and when each animal last called.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Voices {
    pub rng: Rng,
    pub next_ambient: u32,
    pub last: Vec<(u32, u32)>,
}

impl Voices {
    pub fn new(seed: u64) -> Voices {
        Voices {
            rng: Rng::new(seed ^ 0x766f_6963_6573),
            next_ambient: 0,
            last: Vec::new(),
        }
    }
}

/// The hog's grunts; the first is the one it gives on noticing something.
pub const HOG_GRUNTS: [&str; 6] = [
    "hog_grunt_1",
    "hog_grunt_2",
    "hog_grunt_3",
    "hog_grunt_4",
    "hog_grunt_5",
    "hog_grunt_6",
];
/// The gator's bellows; the first is its lunge.
pub const GATOR_BELLOWS: [&str; 2] = ["gator_bellow_1", "gator_bellow_2"];
pub const NIGHT: [&str; 8] = [
    "night_frogs_1",
    "night_frogs_2",
    "night_frogs_3",
    "night_frogs_4",
    "night_insects_1",
    "night_insects_2",
    "night_insects_3",
    "night_insects_4",
];
pub const DAY: [&str; 4] = [
    "day_insects_1",
    "day_insects_2",
    "day_insects_3",
    "day_insects_4",
];
pub const DAWN_AND_DUSK: [&str; 4] = [
    "dawn_swamp_1",
    "dawn_swamp_2",
    "dawn_swamp_3",
    "dawn_swamp_4",
];

/// The background of a part of the day.
pub fn ambient(part: Part) -> &'static [&'static str] {
    match part {
        Part::Night => &NIGHT,
        Part::Day => &DAY,
        Part::Dawn | Part::Dusk => &DAWN_AND_DUSK,
    }
}

/// The voice an animal's event gives, and whether it always sounds.
pub fn voice(event: &Event, species: Species) -> Option<(&'static str, bool)> {
    use Species::*;
    match (event, species) {
        (Event::SquaredUp { .. }, Hog) => Some(("hog_squeal", true)),
        (Event::SquaredUp { .. }, Gator) => Some(("gator_hiss", true)),
        (Event::Charged { .. }, Gator) => Some((GATOR_BELLOWS[0], true)),
        (Event::SquaredUp { .. } | Event::Charged { .. }, Cottonmouth | Turtle) => {
            Some(("snake_hiss", false))
        }
        (Event::Alerted { .. }, Hog) => Some((HOG_GRUNTS[0], false)),
        (Event::Alerted { .. } | Event::Fled { .. }, Deer) => Some(("deer_alarm", false)),
        (Event::Flushed { .. }, _) => Some(("bird_flush", false)),
        _ => None,
    }
}

/// The animal an event is about.
fn about(event: &Event) -> Option<u32> {
    match *event {
        Event::SquaredUp { animal }
        | Event::Charged { animal }
        | Event::Alerted { animal }
        | Event::Fled { animal }
        | Event::Flushed { animal } => Some(animal),
        _ => None,
    }
}

/// The voices of this step's events from `first`, the animals that call, and
/// the background.
pub fn step(world: &mut World, first: usize, events: &mut Vec<Event>) {
    let tick = world.tick;
    let again = steps(world.tuning.voices.again);
    world
        .voices
        .last
        .retain(|&(_, at)| tick.saturating_sub(at) < again);

    let mut heard = Vec::new();
    for event in &events[first..] {
        let Some(id) = about(event) else {
            continue;
        };
        let Some(animal) = world.animal(id) else {
            continue;
        };
        let Some((sound, always)) = voice(event, animal.species) else {
            continue;
        };
        heard.push((id, sound, always, animal.pos));
    }
    for (id, sound, always, pos) in heard {
        let quiet = world.voices.last.iter().any(|&(who, _)| who == id);
        if quiet && !always {
            continue;
        }
        called(world, id, sound, pos, events);
    }

    // The animals that are out, now and then.
    let mut calls = Vec::new();
    for animal in &world.animals {
        let (pool, mean): (&[&'static str], f32) = match animal.species {
            Species::Hog => (&HOG_GRUNTS, world.tuning.voices.hog_idle),
            Species::Gator => (&GATOR_BELLOWS, world.tuning.voices.gator_idle),
            _ => continue,
        };
        if animal.state != State::Graze
            || world.voices.last.iter().any(|&(who, _)| who == animal.id)
            || crate::cover::hidden(world, animal) > world.tuning.voices.hidden
        {
            continue;
        }
        calls.push((animal.id, pool, mean, animal.pos));
    }
    for (id, pool, mean, pos) in calls {
        if world.voices.rng.chance(1.0 / steps(mean).max(1) as f32) {
            let sound = pool[world.voices.rng.index(pool.len())];
            called(world, id, sound, pos, events);
        }
    }

    // The background.
    if tick >= world.voices.next_ambient {
        let pool = ambient(crate::daytime::part(world));
        let sound = pool[world.voices.rng.index(pool.len())];
        events.push(Event::Ambient { sound });
        let [least, most] = world.tuning.voices.ambient_gap;
        world.voices.next_ambient = tick + steps(world.voices.rng.range_f32(least, most));
    }
}

fn called(world: &mut World, id: u32, sound: &'static str, at: Vec2, events: &mut Vec<Event>) {
    world.voices.last.retain(|&(who, _)| who != id);
    world.voices.last.push((id, world.tick));
    events.push(Event::Voice {
        sound,
        x: at.x,
        y: at.y,
    });
}
