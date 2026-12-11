//! The fishing spear (design, "Weapons and tools", M7): the bar hands it over
//! at 1,500 reputation. There is one. Thrown on the left button, it flies 20
//! yards and sticks in the first animal it meets, and stays there, in the
//! living animal or its body, until `b` beside it pulls it out. Taking the body
//! brings it back too. A miss lies where it fell until `b` picks it up, and an
//! animal that leaves with it in, or a body that rots, takes it for the hunt.
//! It is quiet (10) and earns ×4.0: its fight is commitment.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals;
use crate::noise::NoiseKind;
use crate::weapons::Weapon;
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpearTuning {
    /// Its harm, before an animal's armor.
    pub damage: f32,
    /// Yards it flies, and how fast.
    pub range: f32,
    pub speed: f32,
    /// Yards the throw is heard at, and the pull.
    pub noise: f32,
    pub pull_noise: f32,
    /// Yards from its place, or the animal's edge, that `b` reaches it.
    pub reach: f32,
    /// Seconds after a throw or a pull before the next.
    pub throw_gap: f32,
}

/// Where the one spear is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Spear {
    #[default]
    InHand,
    /// In the air: its point, the way it flies, and the pixels it has left.
    Flying { at: Vec2, dir: Vec2, left: f32 },
    /// Stuck in the animal with this id, living or dead.
    In(u32),
    /// On the ground where it fell.
    Ground(Vec2),
    /// Gone for this hunt.
    Lost,
}

/// A throw, with the spear in hand.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) {
    let arms = &mut world.arms;
    if !pressed.mouse_left || arms.gap > 0 || arms.spear != Spear::InHand {
        return;
    }
    let tuning = &world.tuning.spear;
    let face = world.hunter.facing();
    let from = world.hunter.pos() + face * 6.0;
    arms.gap = steps(tuning.throw_gap);
    arms.spear = Spear::Flying {
        at: from,
        dir: face,
        left: yd(tuning.range),
    };
    events.push(Event::Threw);
    world.noises.hunter(from, tuning.noise, NoiseKind::Knife);
    for animal in world.animals.iter_mut() {
        if animal.alive() && animal.encounter {
            animal.loudest = Some(Weapon::louder(animal.loudest, Weapon::Spear));
        }
    }
}

/// The spear on its way, a stretch a step: into the first animal it meets,
/// down where its flight ends, or short of the woods. With an animal gone, it
/// is lost.
pub fn fly(world: &mut World, events: &mut Vec<Event>) {
    match world.arms.spear {
        Spear::Flying { at, dir, left } => {
            let stretch = (yd(world.tuning.spear.speed) / 60.0).min(left);
            let area = world.map_rect();
            let mut best: Option<(usize, f32)> = None;
            for (index, animal) in world.animals.iter().enumerate() {
                if !animal.alive() {
                    continue;
                }
                let row = world.tuning.species.of(animal.species);
                if let Some(along) = crate::weapons::ray_circle(at, dir, animal.pos, yd(row.radius))
                    && along <= stretch
                    && best.is_none_or(|(_, b)| along < b)
                {
                    best = Some((index, along));
                }
            }
            if let Some((index, _)) = best {
                let animal = &world.animals[index];
                let id = animal.id;
                let row = world.tuning.species.of(animal.species);
                let damage = world.tuning.spear.damage * animals::armor(animal, row, at);
                world.arms.spear = Spear::In(id);
                events.push(Event::Speared { animal: id });
                animals::harm(world, index, damage, Weapon::Spear, events);
                return;
            }
            // The woods or the map's edge stop it, a little short. Thrown
            // from under the trees, it flies out of them first.
            let thrown = at - dir * (yd(world.tuning.spear.range) - left);
            let canopy = &world.tuning.terrain.canopy;
            let mut fell = None;
            let mut gone = 0.0;
            while gone < stretch {
                gone = (gone + 2.0).min(stretch);
                let point = at + dir * gone;
                if !area.contains(point) || crate::canopy::stops(&world.map, canopy, thrown, point)
                {
                    fell = Some(at + dir * (gone - 4.0).max(0.0));
                    break;
                }
            }
            let next = at + dir * stretch;
            world.arms.spear = match fell {
                Some(point) => Spear::Ground(point),
                None if left - stretch <= 0.0 => Spear::Ground(next),
                None => Spear::Flying {
                    at: next,
                    dir,
                    left: left - stretch,
                },
            };
            if let Spear::Ground(point) = world.arms.spear {
                events.push(Event::SpearFell {
                    x: point.x,
                    y: point.y,
                });
            }
        }
        Spear::In(id) if world.animal(id).is_none() => {
            world.arms.spear = Spear::Lost;
            events.push(Event::SpearLost);
        }
        _ => {}
    }
}

/// Whether `b` reaches the spear where the hunter stands: on the ground, or in
/// an animal, living or dead.
pub fn in_reach(world: &World) -> bool {
    let pos = world.hunter.pos();
    let reach = yd(world.tuning.spear.reach);
    match world.arms.spear {
        Spear::Ground(at) => pos.distance(at) <= reach,
        Spear::In(id) => world.animal(id).is_some_and(|animal| {
            let row = world.tuning.species.of(animal.species);
            pos.distance(animal.pos) - yd(row.radius) <= reach
        }),
        _ => false,
    }
}

/// `b` on the spear: back in hand, with the small noise of a pull.
pub fn pull(world: &mut World, events: &mut Vec<Event>) {
    let from = match world.arms.spear {
        Spear::In(id) => world.animal(id).map(|animal| animal.id),
        _ => None,
    };
    world.arms.spear = Spear::InHand;
    world.arms.gap = steps(world.tuning.spear.throw_gap);
    let pos = world.hunter.pos();
    world
        .noises
        .hunter(pos, world.tuning.spear.pull_noise, NoiseKind::Step);
    events.push(Event::PulledSpear { animal: from });
}

/// A body taken with the spear in it brings the spear back.
pub fn taken(world: &mut World, id: u32) {
    if world.arms.spear == Spear::In(id) {
        world.arms.spear = Spear::InHand;
    }
}

/// The spear where it is in the swamp: flying, stuck in an animal, or lying.
pub fn draw(world: &World, d: &mut DrawList) {
    let shaft = Color::hex(0x85603f);
    let head = Color::hex(0x9a9ba3);
    let mut put = |tail: Vec2, tip: Vec2| {
        d.stroke(&[tail, tip], 1.5, shaft).tag("spear", 0);
        let dir = (tip - tail).normalized();
        d.stroke(&[tip - dir * 3.0, tip + dir], 2.0, head)
            .tag("spear", 0);
    };
    match world.arms.spear {
        Spear::Flying { at, dir, .. } => put(at - dir * 14.0, at),
        Spear::Ground(at) => {
            let dir = vec2(0.94, -0.34);
            put(at - dir * 7.0, at + dir * 7.0);
        }
        Spear::In(id) => {
            if let Some(animal) = world.animal(id) {
                // Stuck in its back, standing out behind it.
                let dir = Vec2::from_angle(animal.heading + 2.4);
                put(animal.pos + dir * 12.0, animal.pos);
            }
        }
        Spear::InHand | Spear::Lost => {}
    }
}

/// What must never be true of the spear.
pub fn check(world: &World) -> Result<(), String> {
    if let Spear::Flying { left, .. } = world.arms.spear
        && !(0.0..=yd(world.tuning.spear.range) + 0.01).contains(&left)
    {
        return Err(format!("the spear flies with {left} pixels left"));
    }
    if world.arms.held == Weapon::Spear && !world.arms.loadout.contains(&Weapon::Spear) {
        return Err("the spear is in hand but not in the loadout".to_string());
    }
    Ok(())
}
