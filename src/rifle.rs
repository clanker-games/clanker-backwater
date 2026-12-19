//! Granddaddy's scoped rifle (design, "Weapons and tools"): one bullet a pull,
//! straight and far, loud enough to tell the whole swamp where the hunter is,
//! then a slow bolt before the next, so a miss matters. It kills a deer in one
//! shot and a hog or a gator in two or three. The bullet stops at the first
//! animal it meets, and at the woods.
//!
//! Holding the right button with the rifle in hand is the scope: the view
//! slides toward the pointer, up to `scope_reach` yards, so a shot can be lined
//! up past the edge of the screen. The camera reads the slide (`camera.rs`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals;
use crate::noise::NoiseKind;
use crate::weapons::{Trace, Weapon, ray_circle};
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RifleTuning {
    /// The harm of a bullet, before an animal's armor.
    pub damage: f32,
    /// Yards the bullet flies.
    pub range: f32,
    /// Yards the shot is heard at full strength.
    pub noise: f32,
    /// Seconds the bolt takes after a shot.
    pub bolt: f32,
    /// Yards the scope slides the view at most, and the part of the pointer's
    /// distance from the screen's middle that it slides.
    pub scope_reach: f32,
    pub scope_part: f32,
}

/// The bolt worked a step at a time; the event as it closes, for its sound.
pub fn bolt(world: &mut World, events: &mut Vec<Event>) {
    let arms = &mut world.arms;
    if arms.bolt > 0 {
        arms.bolt -= 1;
        if arms.bolt == 0 {
            events.push(Event::BoltWorked);
        }
    }
}

/// The scope: the right button held with the rifle in hand and the pointer on
/// the canvas slides the view toward the pointer.
pub fn scope(world: &mut World, input: &Input) {
    let tuning = &world.tuning.rifle;
    let arms = &mut world.arms;
    let looking = arms.held == Weapon::Rifle && input.mouse_right && !world.hunter.dead;
    let (Some((px, py)), true) = (input.pointer, looking) else {
        arms.scoped = false;
        arms.scope = Vec2::ZERO;
        return;
    };
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let off =
        (vec2(px as f32, py as f32) - vec2(w as f32 / 2.0, h as f32 / 2.0)) * tuning.scope_part;
    let most = yd(tuning.scope_reach);
    let off = if off.length() > most {
        off.normalized() * most
    } else {
        off
    };
    arms.scoped = true;
    arms.scope = vec2(off.x.round(), off.y.round());
}

/// A pull of the trigger, once the bolt is closed.
pub fn step(world: &mut World, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
    let arms = &world.arms;
    if pressed.mouse_left && arms.bolt == 0 && arms.gap == 0 {
        fire(world, input.pointer, events);
    }
}

/// How far a bullet from `from` along `dir` flies: its range, or less where it
/// meets the woods or the map's edge.
pub fn flight(world: &World, from: Vec2, dir: Vec2) -> f32 {
    flight_to(world, from, dir, world.tuning.rifle.range)
}

/// How far anything flying from `from` along `dir` goes, out to `range`
/// yards: less where it meets the woods or the map's edge. A shot from under
/// the trees flies out of them first (`canopy::flight`).
pub fn flight_to(world: &World, from: Vec2, dir: Vec2, range: f32) -> f32 {
    crate::canopy::flight(
        &world.map,
        world.map_rect(),
        &world.tuning.terrain.canopy,
        from,
        dir,
        yd(range),
    )
}

/// A shot: its noise, every animal in an encounter now counts the rifle, and
/// the bullet.
fn fire(world: &mut World, aim: Option<(i32, i32)>, events: &mut Vec<Event>) {
    let tuning = world.tuning.rifle.clone();
    let face = world.hunter.facing();
    let muzzle = world.hunter.pos() + face * 12.0;
    world.arms.bolt = steps(tuning.bolt);
    world.arms.kick = 4;
    events.push(Event::Shot {
        x: muzzle.x,
        y: muzzle.y,
        weapon: Weapon::Rifle,
    });
    world.noises.hunter(muzzle, tuning.noise, NoiseKind::Shot);
    for animal in world.animals.iter_mut() {
        if animal.alive() && animal.encounter {
            animal.loudest = Some(Weapon::louder(animal.loudest, Weapon::Rifle));
        }
    }

    let reach = flight(world, muzzle, face);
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
    let end = match best {
        Some((_, at)) => muzzle + face * at,
        None => muzzle + face * reach,
    };
    let start = world.arms.tick;
    world.arms.traces.push(Trace {
        from: muzzle,
        to: end,
        start,
    });
    if let Some((index, _)) = best {
        // Scoped on a big animal in sight, the player places the shot first.
        if crate::shot_view::wants(world, index) {
            crate::shot_view::open(world, index, muzzle, aim);
            return;
        }
        let animal = &world.animals[index];
        let row = world.tuning.species.of(animal.species);
        let damage = tuning.damage * animals::armor(animal, row, muzzle);
        animals::harm(world, index, damage, Weapon::Rifle, events);
    }
}

/// The scope's ring round the pointer, in the canvas's pixels.
pub fn draw_scope(world: &World, at: Vec2, d: &mut DrawList) {
    if !world.arms.scoped {
        return;
    }
    let ink = Color::hex(0x1a1c2c);
    let points = crate::noise::circle_points(at, 14.0);
    d.stroke(&points, 2.0, ink.with_alpha(200))
        .closed()
        .tag("scope", 0);
    let cream = Color::hex(0xf2efe0);
    d.line(
        at - vec2(14.0, 0.0),
        at + vec2(14.0, 0.0),
        cream.with_alpha(160),
    )
    .tag("scope", 0);
    d.line(
        at - vec2(0.0, 14.0),
        at + vec2(0.0, 14.0),
        cream.with_alpha(160),
    )
    .tag("scope", 0);
}
