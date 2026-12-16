//! The arms: the loadout of two picked at prep, the shotgun and the knife here,
//! the rifle in `rifle.rs`, and M7's revolver and spear in `revolver.rs` and
//! `spear.rs` (design, "Weapons and tools"). The revolver and the spear are
//! the bar's to hand over, at `revolver_at` and `spear_at` reputation.
//!
//! The left button attacks with what is in hand; `1` takes the loadout's first
//! weapon, `2` its second, and the wheel swaps them.
//! The shotgun holds two shells and fires a fan of pellets, terrible up close
//! and weak past its `range`; `b`, or a pull on an empty gun, loads it a shell at
//! a time, slowly. The knife slashes on the left button and thrusts on the
//! right: the thrust is slower to come and does more, and either does more to an
//! animal that is open after its charge. A knife on an animal that never knew
//! the hunter was there kills it clean.
//!
//! A kill earns the species' reputation times the multiplier of the loudest
//! weapon fired in its encounter, from its first alert at the hunter to its
//! death, and more if the hunter took no harm in it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{self, State};
use crate::noise::NoiseKind;
use crate::{Event, World, steps, yd};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weapon {
    Rifle,
    Shotgun,
    Knife,
    /// M7's.
    Revolver,
    Spear,
}

impl Weapon {
    /// Every weapon, loudest first: the order of the prep screen's cards and
    /// of a loadout.
    pub const ALL: [Weapon; 5] = [
        Weapon::Rifle,
        Weapon::Shotgun,
        Weapon::Revolver,
        Weapon::Spear,
        Weapon::Knife,
    ];

    /// How loud it is, the order a kill's multiplier is taken in.
    pub fn rank(self) -> u32 {
        match self {
            Weapon::Knife => 0,
            Weapon::Spear => 1,
            Weapon::Revolver => 2,
            Weapon::Shotgun => 3,
            Weapon::Rifle => 4,
        }
    }

    /// The louder of a weapon already fired and another.
    pub fn louder(fired: Option<Weapon>, weapon: Weapon) -> Weapon {
        match fired {
            Some(before) if before.rank() >= weapon.rank() => before,
            _ => weapon,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Rifle => "RIFLE",
            Weapon::Shotgun => "SHOTGUN",
            Weapon::Knife => "KNIFE",
            Weapon::Revolver => "REVOLVER",
            Weapon::Spear => "SPEAR",
        }
    }
}

/// The weapons owned at a reputation, loudest first: the rifle, the shotgun
/// and the knife from the start, the revolver and the spear once the bar has
/// handed them over.
pub fn owned(rep: u32, tuning: &WeaponsTuning) -> Vec<Weapon> {
    Weapon::ALL
        .into_iter()
        .filter(|weapon| match weapon {
            Weapon::Revolver => rep >= tuning.revolver_at,
            Weapon::Spear => rep >= tuning.spear_at,
            _ => true,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponsTuning {
    /// The shotgun: shells it holds, seconds to load one, seconds between
    /// barrels.
    pub shells: u32,
    pub load_time: f32,
    pub fire_gap: f32,
    /// Pellets a shot, the half width of their fan in radians, and the harm of
    /// one at full strength.
    pub pellets: u32,
    pub spread: f32,
    pub pellet_damage: f32,
    /// Yards: full harm out to half of it, none past twice it.
    pub range: f32,
    pub shot_noise: f32,
    /// The knife's slash: yards of reach past an animal's edge, the half width
    /// of its arc in radians, its harm, and seconds before the next blow.
    pub slash_reach: f32,
    pub slash_arc: f32,
    pub slash_damage: f32,
    pub slash_gap: f32,
    /// The thrust: the same, and the seconds it takes to come.
    pub thrust_reach: f32,
    pub thrust_arc: f32,
    pub thrust_damage: f32,
    pub thrust_wind: f32,
    pub thrust_gap: f32,
    /// Harm times this to an animal open after its charge.
    pub recover_bonus: f32,
    pub knife_noise: f32,
    /// Reputation times these by the loudest weapon of an encounter, and times
    /// `clean_bonus` when it cost the hunter no harm.
    pub rifle_rep: f32,
    pub shotgun_rep: f32,
    pub knife_rep: f32,
    pub revolver_rep: f32,
    pub spear_rep: f32,
    pub clean_bonus: f32,
    /// The reputation the bar hands over the revolver and the spear at (M7).
    pub revolver_at: u32,
    pub spear_at: u32,
    /// Seconds a shot's trace and a blade's arc are drawn.
    pub trace_time: f32,
}

impl WeaponsTuning {
    pub fn multiplier(&self, weapon: Weapon) -> f32 {
        match weapon {
            Weapon::Rifle => self.rifle_rep,
            Weapon::Shotgun => self.shotgun_rep,
            Weapon::Knife => self.knife_rep,
            Weapon::Revolver => self.revolver_rep,
            Weapon::Spear => self.spear_rep,
        }
    }
}

/// A pellet's path, drawn a moment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub from: Vec2,
    pub to: Vec2,
    pub start: u32,
}

/// A blade's arc, drawn a moment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Swing {
    pub pos: Vec2,
    pub angle: f32,
    pub reach: f32,
    pub arc: f32,
    pub start: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arms {
    /// The two weapons picked at prep, loudest first: `1` and `2`.
    pub loadout: [Weapon; 2],
    pub held: Weapon,
    pub shells: u32,
    /// Loading: steps into the shell going in, while it is loading.
    pub loading: Option<u32>,
    /// Steps before the next shot or blow.
    pub gap: u32,
    /// Steps left before a thrust lands, while it comes.
    pub thrust_wind: u32,
    /// The shotgun's kick, in pixels, drawn.
    pub kick: u32,
    pub traces: Vec<Trace>,
    pub swings: Vec<Swing>,
    /// Steps counted, for the traces.
    pub tick: u32,
    /// Steps left of the rifle's bolt, after a shot.
    pub bolt: u32,
    /// Looking through the rifle's scope, and the pixels it slides the view.
    pub scoped: bool,
    pub scope: Vec2,
    /// The revolver's rounds in the cylinder (M7).
    pub rounds: u32,
    /// Where the one spear is (M7).
    pub spear: crate::spear::Spear,
}

impl Arms {
    /// The arms of a hunt with `loadout`, the first in hand.
    pub fn new(tuning: &WeaponsTuning, rounds: u32, loadout: [Weapon; 2]) -> Arms {
        Arms {
            loadout,
            held: loadout[0],
            shells: tuning.shells,
            loading: None,
            gap: 0,
            thrust_wind: 0,
            kick: 0,
            traces: Vec::new(),
            swings: Vec::new(),
            tick: 0,
            bolt: 0,
            scoped: false,
            scope: Vec2::ZERO,
            rounds,
            spear: crate::spear::Spear::InHand,
        }
    }
}

/// One step of the arms: swapping, loading, firing and the knife.
pub fn step(world: &mut World, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
    let tuning = world.tuning.weapons.clone();
    let arms = &mut world.arms;
    arms.tick += 1;
    let life = steps(tuning.trace_time);
    let now = arms.tick;
    arms.traces.retain(|trace| now - trace.start < life);
    arms.swings.retain(|swing| now - swing.start < life);
    arms.gap = arms.gap.saturating_sub(1);
    arms.kick = arms.kick.saturating_sub(1);

    // Swapping, between the two of the loadout.
    let [first, second] = arms.loadout;
    let want = if pressed.digit(1) {
        Some(first)
    } else if pressed.digit(2) {
        Some(second)
    } else if input.wheel != 0 {
        Some(if arms.held == first { second } else { first })
    } else {
        None
    };
    if let Some(weapon) = want
        && weapon != arms.held
    {
        arms.held = weapon;
        arms.loading = None;
        arms.thrust_wind = 0;
    }

    crate::rifle::bolt(world, events);
    crate::rifle::scope(world, input);
    // The spear flies on, and is lost with an animal that goes, whatever is in
    // hand; the revolver loads on the move, through a roll too.
    crate::spear::fly(world, events);
    if world.arms.held == Weapon::Revolver {
        crate::revolver::load(world, pressed, events);
    }
    let arms = &mut world.arms;
    if world.hunter.rolling() || world.hunter.held_by.is_some() {
        arms.thrust_wind = 0;
        return;
    }

    match arms.held {
        Weapon::Rifle => crate::rifle::step(world, input, pressed, events),
        Weapon::Shotgun => {
            if pressed.mouse_left && arms.gap == 0 {
                if arms.shells > 0 {
                    arms.loading = None;
                    fire(world, &tuning, events);
                    return;
                }
                arms.loading.get_or_insert(0);
            }
            if pressed.b && arms.shells < tuning.shells {
                arms.loading.get_or_insert(0);
            }
            if let Some(into) = arms.loading {
                let into = into + 1;
                if into >= steps(tuning.load_time) {
                    arms.shells += 1;
                    events.push(Event::Loaded {
                        shells: arms.shells,
                    });
                    arms.loading = if arms.shells < tuning.shells {
                        Some(0)
                    } else {
                        None
                    };
                } else {
                    arms.loading = Some(into);
                }
            }
        }
        Weapon::Revolver => crate::revolver::step(world, pressed, events),
        Weapon::Spear => crate::spear::step(world, pressed, events),
        Weapon::Knife => {
            if arms.thrust_wind > 0 {
                arms.thrust_wind -= 1;
                if arms.thrust_wind == 0 {
                    arms.gap = steps(tuning.thrust_gap);
                    events.push(Event::Thrust);
                    knife(world, &tuning, true, events);
                }
            } else if pressed.mouse_right && arms.gap == 0 {
                arms.thrust_wind = steps(tuning.thrust_wind);
            } else if pressed.mouse_left && arms.gap == 0 {
                arms.gap = steps(tuning.slash_gap);
                events.push(Event::Slashed);
                knife(world, &tuning, false, events);
            }
        }
    }
}

/// Harm at `distance` yards, as a part of a pellet's full harm.
pub fn falloff(distance: f32, range: f32) -> f32 {
    if distance <= range * 0.5 {
        1.0
    } else {
        (1.0 - (distance - range * 0.5) / (range * 1.5)).max(0.0)
    }
}

/// Where a ray from `from` along `dir` first meets a circle, as a distance.
pub(crate) fn ray_circle(from: Vec2, dir: Vec2, center: Vec2, radius: f32) -> Option<f32> {
    let to = center - from;
    let along = to.dot(dir);
    if along < 0.0 {
        return None;
    }
    let off = to.dot(to) - along * along;
    let r2 = radius * radius;
    if off > r2 {
        return None;
    }
    Some((along - (r2 - off).sqrt()).max(0.0))
}

/// A shot: its noise, every animal in an encounter now counts it, and the
/// pellets.
fn fire(world: &mut World, tuning: &WeaponsTuning, events: &mut Vec<Event>) {
    let hunter = &world.hunter;
    let face = hunter.facing();
    let muzzle = hunter.pos() + face * 10.0;
    let aim = hunter.aim;
    world.arms.shells -= 1;
    world.arms.gap = steps(tuning.fire_gap);
    world.arms.kick = 3;
    events.push(Event::Shot {
        x: muzzle.x,
        y: muzzle.y,
        weapon: Weapon::Shotgun,
    });
    world
        .noises
        .hunter(muzzle, tuning.shot_noise, NoiseKind::Shot);
    for animal in world.animals.iter_mut() {
        if animal.alive() && animal.encounter {
            animal.loudest = Some(Weapon::louder(animal.loudest, Weapon::Shotgun));
        }
    }

    let reach = yd(tuning.range * 2.0);
    let mut harm: Vec<(usize, f32)> = Vec::new();
    let count = tuning.pellets.max(1);
    let jitter = tuning.spread / count as f32;
    for i in 0..count {
        let t = if count > 1 {
            i as f32 / (count - 1) as f32 * 2.0 - 1.0
        } else {
            0.0
        };
        let angle = aim + tuning.spread * t + world.rng.range_f32(-jitter, jitter);
        let dir = Vec2::from_angle(angle);
        let mut best: Option<(usize, f32)> = None;
        for (index, animal) in world.animals.iter().enumerate() {
            if !animal.alive() {
                continue;
            }
            let row = world.tuning.species.of(animal.species);
            if let Some(at) = ray_circle(muzzle, dir, animal.pos, yd(row.radius))
                && at <= reach
                && best.is_none_or(|(_, b)| at < b)
            {
                best = Some((index, at));
            }
        }
        let end = match best {
            Some((index, at)) => {
                let animal = &world.animals[index];
                let row = world.tuning.species.of(animal.species);
                let part =
                    falloff(at / yd(1.0), tuning.range) * animals::armor(animal, row, muzzle);
                let damage = tuning.pellet_damage * part;
                if damage > 0.0 {
                    match harm.iter_mut().find(|(seen, _)| *seen == index) {
                        Some((_, total)) => *total += damage,
                        None => harm.push((index, damage)),
                    }
                }
                muzzle + dir * at
            }
            None => muzzle + dir * reach.min(yd(tuning.range * 1.5)),
        };
        let start = world.arms.tick;
        world.arms.traces.push(Trace {
            from: muzzle,
            to: end,
            start,
        });
    }
    for (index, damage) in harm {
        let rounded = (damage * 100.0).round() / 100.0;
        animals::harm(world, index, rounded, Weapon::Shotgun, events);
    }
}

/// A slash or a thrust: every animal whose edge is in reach and in the arc.
fn knife(world: &mut World, tuning: &WeaponsTuning, thrust: bool, events: &mut Vec<Event>) {
    let (reach, arc, base) = if thrust {
        (tuning.thrust_reach, tuning.thrust_arc, tuning.thrust_damage)
    } else {
        (tuning.slash_reach, tuning.slash_arc, tuning.slash_damage)
    };
    let pos = world.hunter.pos();
    let face = world.hunter.facing();
    world
        .noises
        .hunter(pos, tuning.knife_noise, NoiseKind::Knife);
    let start = world.arms.tick;
    world.arms.swings.push(Swing {
        pos,
        angle: world.hunter.aim,
        reach: yd(reach),
        arc,
        start,
    });
    for animal in world.animals.iter_mut() {
        if animal.alive() && animal.encounter {
            animal.loudest = Some(Weapon::louder(animal.loudest, Weapon::Knife));
        }
    }
    let mut hits = Vec::new();
    for (index, animal) in world.animals.iter().enumerate() {
        if !animal.alive() {
            continue;
        }
        let row = world.tuning.species.of(animal.species);
        let to = animal.pos - pos;
        let distance = to.length();
        let edge = distance - yd(row.radius);
        if edge > yd(reach) {
            continue;
        }
        let inside = distance <= yd(row.radius);
        let cos = if distance > 0.001 {
            to.normalized().dot(face)
        } else {
            1.0
        };
        if !inside && cos < trig::cos(arc) {
            continue;
        }
        let damage = if animal.state.unaware() {
            // It never knew: a clean kill.
            animal.hp
        } else {
            let open = if animal.state == State::Recover {
                tuning.recover_bonus
            } else {
                1.0
            };
            base * open * animals::armor(animal, row, pos)
        };
        hits.push((index, damage));
    }
    for (index, damage) in hits {
        animals::harm(world, index, damage, Weapon::Knife, events);
    }
}

/// The pellets' traces and the blades' arcs.
pub fn draw(arms: &Arms, _tick: u32, d: &mut DrawList) {
    let life = 8.0;
    for (i, trace) in arms.traces.iter().enumerate() {
        let age = arms.tick.saturating_sub(trace.start) as f32;
        let alpha = (220.0 * (1.0 - age / life)).max(40.0) as u8;
        d.stroke(
            &[trace.from, trace.to],
            1.0,
            Color::hex(0xf2efe0).with_alpha(alpha),
        )
        .tag("pellet", i as u32);
    }
    for (i, swing) in arms.swings.iter().enumerate() {
        let age = arms.tick.saturating_sub(swing.start) as f32;
        let alpha = (220.0 * (1.0 - age / life)).max(40.0) as u8;
        let mut points = Vec::new();
        let parts = 8;
        for k in 0..=parts {
            let t = k as f32 / parts as f32 * 2.0 - 1.0;
            points.push(
                swing.pos + Vec2::from_angle(swing.angle + swing.arc * t) * (swing.reach + 8.0),
            );
        }
        d.stroke(&points, 2.0, Color::hex(0x9a9ba3).with_alpha(alpha))
            .tag("swing", i as u32);
    }
}
