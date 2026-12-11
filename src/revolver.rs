//! The revolver (design, "Weapons and tools", M7): the bar hands it over at
//! 800 reputation. Six rounds, a quick pull each, a bullet that carries 30
//! yards and stops at the first animal and at the woods. Its fight is rhythm:
//! it loads one round at a time, on `b` or a pull on an empty gun, and the
//! loading goes on while the hunter moves and rolls, so a fight is fire, roll,
//! load, fire. Heard at 60 yards, it is quieter than the shotgun and earns
//! more (×3.0).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals;
use crate::noise::NoiseKind;
use crate::weapons::{Trace, Weapon, ray_circle};
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevolverTuning {
    /// Rounds the cylinder holds, and seconds to load one.
    pub rounds: u32,
    pub load_time: f32,
    /// Seconds between pulls.
    pub fire_gap: f32,
    /// The harm of a bullet, before an animal's armor.
    pub damage: f32,
    /// Yards the bullet flies, and yards the shot is heard at full strength.
    pub range: f32,
    pub noise: f32,
}

/// Loading, a round at a time: begun by `b` short of a full cylinder, or by a
/// pull on an empty one (`step`); it goes on until the cylinder is full or the
/// gun fires. It goes on through a roll, as the hunter moves.
pub fn load(world: &mut World, pressed: &Input, events: &mut Vec<Event>) {
    let tuning = &world.tuning.revolver;
    let arms = &mut world.arms;
    if pressed.b && arms.rounds < tuning.rounds && world.hunter.held_by.is_none() {
        arms.loading.get_or_insert(0);
    }
    let Some(into) = arms.loading else {
        return;
    };
    let into = into + 1;
    if into < steps(tuning.load_time) {
        arms.loading = Some(into);
        return;
    }
    arms.rounds += 1;
    events.push(Event::Loaded {
        shells: arms.rounds,
    });
    arms.loading = (arms.rounds < tuning.rounds).then_some(0);
}

/// A pull: a shot if there is a round, loading if there is none.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) {
    let arms = &mut world.arms;
    if !pressed.mouse_left || arms.gap > 0 {
        return;
    }
    if arms.rounds == 0 {
        arms.loading.get_or_insert(0);
        return;
    }
    arms.loading = None;
    fire(world, events);
}

/// A shot: its noise, every animal in an encounter now counts the revolver if
/// it was the loudest yet, and the bullet.
fn fire(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.revolver.clone();
    let face = world.hunter.facing();
    let muzzle = world.hunter.pos() + face * 9.0;
    world.arms.rounds -= 1;
    world.arms.gap = steps(tuning.fire_gap);
    world.arms.kick = 2;
    events.push(Event::Shot {
        x: muzzle.x,
        y: muzzle.y,
        weapon: Weapon::Revolver,
    });
    world.noises.hunter(muzzle, tuning.noise, NoiseKind::Shot);
    for animal in world.animals.iter_mut() {
        if animal.alive() && animal.encounter {
            animal.loudest = Some(Weapon::louder(animal.loudest, Weapon::Revolver));
        }
    }
    let reach = crate::rifle::flight_to(world, muzzle, face, tuning.range);
    let mut best: Option<(usize, f32)> = None;
    for (index, animal) in world.animals.iter().enumerate() {
        if !animal.alive() {
            continue;
        }
        let row = world.tuning.species.of(animal.species);
        if let Some(at) = ray_circle(muzzle, face, animal.pos, yd(row.radius))
            && at <= reach
            && best.is_none_or(|(_, b)| at < b)
        {
            best = Some((index, at));
        }
    }
    let end = muzzle + face * best.map_or(reach, |(_, at)| at);
    let start = world.arms.tick;
    world.arms.traces.push(Trace {
        from: muzzle,
        to: end,
        start,
    });
    if let Some((index, _)) = best {
        let animal = &world.animals[index];
        let row = world.tuning.species.of(animal.species);
        let damage = tuning.damage * animals::armor(animal, row, muzzle);
        animals::harm(world, index, damage, Weapon::Revolver, events);
    }
}
