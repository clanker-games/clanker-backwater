//! How a hit feels (asked for by the owner, 2026-12-16, after playing: combat
//! didn't feel great). Nothing here changes how much harm a blow does or when
//! an animal warns; it makes a blow that lands read as one:
//!
//! - **A hit freeze**: the world holds still for a few steps at a hit, longer
//!   at a kill, so the blow lands with weight.
//! - **A flash**: the animal goes cream for a moment.
//! - **Knockback**: the blow shoves the animal, or the body, away from the
//!   hunter, more for a heavy weapon and a big part of its life, less for a
//!   heavy animal, much less for a hog in its charge, which runs on through it.
//! - **Blood** sprayed away from the hunter, more for a harder blow, and dust
//!   kicked up under a big shove.
//! - **The camera shakes**: a little at a hit, more at a kill, most when the
//!   hunter is hurt, and the screen's edge goes red at a hurt.
//! - **The animal reacts**: it flinches (squashed a pixel and turned a little
//!   away) and staggers, slowed for a moment; once under `limp_below` of its
//!   life it limps, slower, bobbing, dripping blood as it goes.
//!
//! A charge and a lunge never slow: the hog's straight line and the gator's
//! burst move by their own code, so the roll through a charge is timed as
//! before.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{self, Animal, Species, State};
use crate::terrain::Ground;
use crate::weapons::Weapon;
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImpactTuning {
    /// Seconds the world holds still at a hit, and at a kill.
    pub freeze: f32,
    pub freeze_kill: f32,
    /// Seconds an animal shows cream after a hit.
    pub flash: f32,
    /// Yards a blow shoves an animal at most, by weapon, for a blow of
    /// `push_full` of its life or more; a smaller one shoves less, down to
    /// `push_least` of it.
    pub push: PerWeapon,
    pub push_full: f32,
    pub push_least: f32,
    /// Seconds the shove takes, and the part of it a charging hog takes.
    pub push_time: f32,
    pub push_charging: f32,
    /// Seconds an animal staggers after a hit, and its speed then.
    pub stagger: f32,
    pub stagger_speed: f32,
    /// Under this part of its life an animal limps, at this part of its speed,
    /// and drips blood every `drip_every` seconds.
    pub limp_below: f32,
    pub limp_speed: f32,
    pub drip_every: f32,
    /// The camera's shake, pixels and seconds: at a hit, at a kill, and at a
    /// hurt.
    pub shake_hit: f32,
    pub shake_kill: f32,
    pub shake_hurt: f32,
    pub shake_time: f32,
    /// Seconds the screen's edge is red after a hurt.
    pub hurt_edge: f32,
}

/// A number for each weapon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerWeapon {
    pub rifle: f32,
    pub shotgun: f32,
    pub revolver: f32,
    pub spear: f32,
    pub knife: f32,
}

impl PerWeapon {
    pub fn of(&self, weapon: Weapon) -> f32 {
        match weapon {
            Weapon::Rifle => self.rifle,
            Weapon::Shotgun => self.shotgun,
            Weapon::Revolver => self.revolver,
            Weapon::Spear => self.spear,
            Weapon::Knife => self.knife,
        }
    }
}

/// The world's part: the freeze, the shake and the red edge.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Feel {
    /// Steps the world still holds still.
    pub freeze: u32,
    /// Steps of shake left, and its pixels.
    pub shake: u32,
    pub shake_px: f32,
    /// Steps of the red edge left.
    pub hurt: u32,
    /// Steps counted, through freezes too, for the shake's jitter.
    pub frames: u32,
}

/// Blood sprayed away from the blow, and the dust of a hard shove.
const SPRAY: Emitter = Emitter {
    count: 8,
    life: 20,
    speed: 140.0,
    angle: 0.0,
    spread: 0.9,
    gravity: 0.0,
    size: 2.0,
    color: Color::hex(0xa3343a),
    fade: true,
};

const DROP: Emitter = Emitter {
    count: 2,
    life: 90,
    speed: 2.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 2.0,
    color: Color::hex(0x5e1f2e),
    fade: true,
};

const KICK: Emitter = Emitter {
    count: 7,
    life: 18,
    speed: 20.0,
    angle: 0.0,
    spread: 1.4,
    gravity: -8.0,
    size: 2.0,
    color: Color::hex(0xa08257),
    fade: true,
};

/// The muzzle's flash: a few bright sparks the way the gun points.
const MUZZLE: Emitter = Emitter {
    count: 6,
    life: 6,
    speed: 70.0,
    angle: 0.0,
    spread: 0.5,
    gravity: 0.0,
    size: 2.0,
    color: Color::hex(0xe8b83f),
    fade: true,
};

/// A blow landed on the animal at `index`, of `damage` from `weapon`, out of
/// `life`, the hit points its row gives it whole: the flash, the shove, the
/// blood, the stagger, the freeze and the shake. Called by `animals::harm`
/// before it decides the death, so a killing blow shoves the body too.
pub fn struck(world: &mut World, index: usize, damage: f32, weapon: Weapon, life: f32) {
    let tuning = world.tuning.impact.clone();
    let from = world.hunter.pos();
    let tick = world.tick;
    let animal = &mut world.animals[index];
    let to = animal.pos - from;
    let away = if to.length() > 0.001 {
        to.normalized()
    } else {
        animal.facing()
    };
    let part = if life > 0.0 { damage / life } else { 1.0 };
    let kill = animal.hp - damage <= 0.0;
    animal.flash = steps(tuning.flash);
    // The shove: a part of the weapon's yards, by the part of the life the
    // blow took, over `push_time`.
    let full = if tuning.push_full > 0.0 {
        (part / tuning.push_full).clamp(tuning.push_least, 1.0)
    } else {
        1.0
    };
    let mut yards = tuning.push.of(weapon) * full;
    if animal.state == State::Charge || animal.state == State::DeathRoll {
        yards *= tuning.push_charging;
    }
    let push_steps = steps(tuning.push_time).max(1);
    // Each step of the shove goes a little less than the one before: the
    // first `2 / (n + 1)` of it, down to nothing.
    animal.knock = away * yd(yards) * 2.0 / (push_steps as f32 + 1.0);
    animal.knock_left = push_steps;
    if !kill && animal.state != State::Charge {
        animal.stagger = steps(tuning.stagger);
        // A flinch: turned a little away from the blow.
        let turn = if away.perpendicular().dot(animal.facing()) >= 0.0 {
            0.25
        } else {
            -0.25
        };
        animal.heading = animals::wrap(animal.heading + turn * full);
    }
    // Blood the way the blow went, more for a harder one.
    let spray = Emitter {
        angle: away.angle(),
        count: (6.0 + 10.0 * full) as u32,
        speed: SPRAY.speed * (0.6 + 0.6 * full),
        ..SPRAY
    };
    let at = animal.pos;
    let id = animal.id;
    world
        .bursts
        .push(Burst::new(spray, at, tick, id.wrapping_mul(7) ^ 1));
    if yards >= 1.0 {
        let kick = Emitter {
            angle: (-away).angle(),
            ..KICK
        };
        world
            .bursts
            .push(Burst::new(kick, at, tick, id.wrapping_mul(7) ^ 2));
    }
    let feel = &mut world.feel;
    let (freeze, shake) = if kill {
        (tuning.freeze_kill, tuning.shake_kill)
    } else {
        (tuning.freeze, tuning.shake_hit * (0.5 + full * 0.5))
    };
    feel.freeze = feel.freeze.max(steps(freeze));
    shake_by(feel, shake, steps(tuning.shake_time));
}

fn shake_by(feel: &mut Feel, px: f32, length: u32) {
    if px <= 0.0 || length == 0 {
        return;
    }
    if feel.shake == 0 || px >= feel.shake_px {
        feel.shake_px = px;
    }
    feel.shake = feel.shake.max(length);
}

/// Whether the world holds still this step, counting the freeze down.
pub fn frozen(world: &mut World) -> bool {
    world.feel.frames = world.feel.frames.wrapping_add(1);
    if world.feel.freeze == 0 {
        return false;
    }
    world.feel.freeze -= 1;
    count_down(&mut world.feel);
    true
}

fn count_down(feel: &mut Feel) {
    feel.shake = feel.shake.saturating_sub(1);
    feel.hurt = feel.hurt.saturating_sub(1);
}

/// One step of every animal's flash, shove, stagger and limp, and the shake
/// and the red edge; then what this step's events ask: a muzzle's flash at a
/// shot, the shake and the edge at a hurt.
pub fn step(world: &mut World, first: usize, events: &[Event]) {
    let tuning = world.tuning.impact.clone();
    let tick = world.tick;
    let area = world.map_rect();
    count_down(&mut world.feel);
    let rows: Vec<f32> = world
        .animals
        .iter()
        .map(|animal| world.row_of(animal).hp)
        .collect();
    let World {
        animals,
        map,
        bursts,
        ..
    } = world;
    for (animal, life) in animals.iter_mut().zip(rows) {
        animal.flash = animal.flash.saturating_sub(1);
        animal.stagger = animal.stagger.saturating_sub(1);
        if animal.knock_left > 0 {
            let next = animal.pos + animal.knock;
            if may_stand(map, area, animal, next) {
                animal.pos = next;
            } else {
                animal.knock_left = 1;
            }
            animal.knock_left -= 1;
            let n = animal.knock_left as f32;
            animal.knock = if n > 0.0 {
                animal.knock * (n / (n + 1.0))
            } else {
                Vec2::ZERO
            };
        }
        // Its pace: slowed while it staggers, and while it limps.
        let wounded = animal.alive() && life > 0.0 && animal.hp < life * tuning.limp_below;
        let mut pace = if wounded { tuning.limp_speed } else { 1.0 };
        pace = pace.min(animal.lame);
        if animal.stagger > 0 {
            pace *= tuning.stagger_speed;
        }
        animal.pace = pace;
        animal.limping = wounded || animal.lame < 1.0 || animal.bled > 0.0;
        let every = steps(tuning.drip_every).max(1);
        if animal.alive() && animal.limping && (tick + animal.id).is_multiple_of(every) {
            bursts.push(Burst::new(DROP, animal.pos, tick, animal.id ^ 0xd209));
        }
    }
    for event in &events[first..] {
        match *event {
            Event::Hurt { .. } => {
                let length = steps(tuning.shake_time) * 2;
                shake_by(&mut world.feel, tuning.shake_hurt, length);
                world.feel.hurt = steps(tuning.hurt_edge);
            }
            Event::Shot { x, y, .. } => {
                let muzzle = Emitter {
                    angle: world.hunter.facing().angle(),
                    ..MUZZLE
                };
                world
                    .bursts
                    .push(Burst::new(muzzle, vec2(x, y), tick, 0x5a07));
            }
            _ => {}
        }
    }
}

/// Whether a shove may put the animal at `point`: on the map, and on the same
/// kind of ground it is on or ground as good for its kind, never into the deep
/// water for a land animal or out of the water's reach for one that lives in
/// it, and never into the thick woods.
fn may_stand(map: &Map, area: Rect, animal: &Animal, point: Vec2) -> bool {
    if !area.contains(point) {
        return false;
    }
    let here = Ground::at(map, animal.pos);
    let there = Ground::at(map, point);
    if here == there {
        return true;
    }
    match animal.species {
        Species::Gator | Species::Turtle | Species::Cottonmouth => there.wet() == here.wet(),
        _ => !matches!(there, Ground::Water | Ground::Woods),
    }
}

/// The camera's offset this frame: a jitter of the shake's pixels, less as it
/// runs out.
pub fn shake(world: &World) -> Vec2 {
    let feel = &world.feel;
    if feel.shake == 0 || feel.shake_px <= 0.0 {
        return Vec2::ZERO;
    }
    let length = steps(world.tuning.impact.shake_time).max(1) as f32;
    let left = (feel.shake as f32 / length).min(1.0);
    let px = (feel.shake_px * left).round();
    let n = feel.frames.wrapping_mul(2_654_435_761);
    let x = if n & 1 == 0 { px } else { -px };
    let y = if n & 2 == 0 { px } else { -px } * 0.5;
    vec2(x, y.round())
}

/// The red edge of a hurt, over everything but the HUD's text.
pub fn draw_edge(world: &World, d: &mut DrawList) {
    if world.feel.hurt == 0 {
        return;
    }
    let length = steps(world.tuning.impact.hurt_edge).max(1) as f32;
    let alpha = (150.0 * world.feel.hurt as f32 / length) as u8;
    let red = Color::hex(0xa3343a).with_alpha(alpha);
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let t = 6.0;
    for rect in [
        Rect::new(0.0, 0.0, w, t),
        Rect::new(0.0, h - t, w, t),
        Rect::new(0.0, t, t, h - t * 2.0),
        Rect::new(w - t, t, t, h - t * 2.0),
    ] {
        d.rect(rect, red).tag("hurt_edge", 0);
    }
}

/// How an animal's figure is drawn this step: a pixel's bob while it limps
/// and a tremble side to side while it staggers.
pub fn bob(animal: &Animal, tick: u32) -> Vec2 {
    if animal.limping && animal.alive() && (tick / 6) % 2 == 1 {
        vec2(0.0, 1.0)
    } else {
        Vec2::ZERO
    }
}

pub fn tremble(animal: &Animal, tick: u32) -> Vec2 {
    if animal.stagger > 0 && animal.alive() {
        let side = animal.facing().perpendicular();
        if (tick / 2).is_multiple_of(2) {
            side
        } else {
            -side
        }
    } else {
        Vec2::ZERO
    }
}

/// The per-step rules: a pace in 0 to 1, no shove left without steps.
pub fn check(world: &World) -> Result<(), String> {
    for animal in &world.animals {
        if !(0.0..=1.0).contains(&animal.pace) {
            return Err(format!(
                "animal {} has a pace of {}",
                animal.id, animal.pace
            ));
        }
        if animal.knock_left == 0 && animal.knock != Vec2::ZERO {
            return Err(format!("animal {} keeps a shove with no steps", animal.id));
        }
    }
    Ok(())
}
