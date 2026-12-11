//! The supplies (design, "Weapons and tools", M7): the bear trap, the bait and
//! the call, a few of each a hunt, on `4`, `5` and `6`.
//!
//! - **The trap** goes down at the hunter's feet, quiet to set (3). An animal
//!   that charges or lunges over it is held where it is, `trap_hold` seconds,
//!   as if open after its charge, and the trap springs loud (30). It never
//!   kills, and it is spent.
//! - **The bait** goes down at the hunter's feet and has a plume of its own,
//!   carried down the wind as the hunter's is. An animal with a nose that
//!   grazes inside it walks up to the bait. Where it is put against the wind
//!   is the whole use of it.
//! - **The call** is a noise made on purpose (40), thrown at the pointer up to
//!   `call_throw` yards, or where the hunter stands. Nothing takes it for the
//!   hunter: animals answer it as they answer any noise, by their rows, so a
//!   hog comes to look and a deer looks up.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::State;
use crate::hunt::Phase;
use crate::noise::NoiseKind;
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolsTuning {
    /// How many of each a hunt starts with.
    pub traps: u32,
    pub baits: u32,
    pub calls: u32,
    /// The trap: yards from it, past the animal's edge, that springs it;
    /// seconds it holds; its noise set and sprung.
    pub trap_reach: f32,
    pub trap_hold: f32,
    pub set_noise: f32,
    pub sprung_noise: f32,
    /// The bait: seconds it lasts, the strength of its scent as a part of the
    /// hunter's, and the noise of putting it down.
    pub bait_time: f32,
    pub bait_scent: f32,
    pub bait_noise: f32,
    /// The call: how loud, how far it is thrown at most, seconds between two.
    pub call_noise: f32,
    pub call_throw: f32,
    pub call_gap: f32,
}

/// A trap on the ground: where, and whether it has sprung.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trap {
    pub pos: Vec2,
    pub sprung: bool,
}

/// Bait on the ground: where, and the steps it has left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bait {
    pub pos: Vec2,
    pub left: u32,
}

/// The supplies of a hunt: what is left to use, and what is down.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tools {
    pub traps_left: u32,
    pub baits_left: u32,
    pub calls_left: u32,
    pub traps: Vec<Trap>,
    pub baits: Vec<Bait>,
    /// Steps before the next call.
    pub call_gap: u32,
}

impl Tools {
    pub fn new(tuning: &ToolsTuning) -> Tools {
        Tools {
            traps_left: tuning.traps,
            baits_left: tuning.baits,
            calls_left: tuning.calls,
            ..Tools::default()
        }
    }
}

/// The keys: `4` sets a trap, `5` puts down bait, `6` calls.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) {
    let tuning = world.tuning.tools.clone();
    world.tools.call_gap = world.tools.call_gap.saturating_sub(1);
    let hunter = &world.hunter;
    let free =
        world.phase == Phase::Hunt && !hunter.dead && !hunter.rolling() && hunter.held_by.is_none();
    let pos = hunter.pos();
    if free && pressed.digit(4) && world.tools.traps_left > 0 {
        world.tools.traps_left -= 1;
        world.tools.traps.push(Trap { pos, sprung: false });
        world.noises.hunter(pos, tuning.set_noise, NoiseKind::Step);
        events.push(Event::SetTrap { x: pos.x, y: pos.y });
    }
    if free && pressed.digit(5) && world.tools.baits_left > 0 {
        world.tools.baits_left -= 1;
        world.tools.baits.push(Bait {
            pos,
            left: steps(tuning.bait_time),
        });
        world.noises.hunter(pos, tuning.bait_noise, NoiseKind::Step);
        events.push(Event::Baited { x: pos.x, y: pos.y });
    }
    if free && pressed.digit(6) && world.tools.calls_left > 0 && world.tools.call_gap == 0 {
        world.tools.calls_left -= 1;
        world.tools.call_gap = steps(tuning.call_gap);
        let at = call_at(world, pressed.pointer, tuning.call_throw);
        world.noises.decoy(at, tuning.call_noise, NoiseKind::Call);
        events.push(Event::Called { x: at.x, y: at.y });
    }
    springs(world, &tuning, events);
    lure(world, &tuning);
}

/// Where a call is made: at the pointer, no farther than `throw` yards, and
/// on the map; where the hunter stands with no pointer.
pub fn call_at(world: &World, pointer: Option<(i32, i32)>, throw: f32) -> Vec2 {
    let pos = world.hunter.pos();
    let Some((px, py)) = pointer else {
        return pos;
    };
    let to = world.camera + vec2(px as f32, py as f32) - pos;
    let most = yd(throw);
    let to = if to.length() > most {
        to.normalized() * most
    } else {
        to
    };
    let area = world.map_rect();
    let at = pos + to;
    vec2(
        at.x.clamp(area.x + 1.0, area.x + area.w - 1.0),
        at.y.clamp(area.y + 1.0, area.y + area.h - 1.0),
    )
}

/// A trap under a charging animal springs: it holds the animal still, open,
/// for `trap_hold`, and is heard.
fn springs(world: &mut World, tuning: &ToolsTuning, events: &mut Vec<Event>) {
    for t in 0..world.tools.traps.len() {
        let trap = world.tools.traps[t];
        if trap.sprung {
            continue;
        }
        let caught = world.animals.iter().position(|animal| {
            let row = world.tuning.species.of(animal.species);
            animal.alive()
                && animal.state == State::Charge
                && animal.pos.distance(trap.pos) <= yd(row.radius + tuning.trap_reach)
        });
        let Some(index) = caught else {
            continue;
        };
        world.tools.traps[t].sprung = true;
        let animal = &mut world.animals[index];
        animal.stunned = false;
        animal.charge_left = 0.0;
        animal.begin(State::Recover, events);
        animal.until = steps(tuning.trap_hold);
        let id = animal.id;
        world
            .noises
            .decoy(trap.pos, tuning.sprung_noise, NoiseKind::Trap);
        events.push(Event::TrapSprung { animal: id });
    }
}

/// The bait's plumes, and the noses in them: an animal with a nose, grazing
/// and unaware inside one, walks up to the bait. Spent bait is gone.
fn lure(world: &mut World, tuning: &ToolsTuning) {
    for bait in world.tools.baits.iter_mut() {
        bait.left = bait.left.saturating_sub(1);
    }
    world.tools.baits.retain(|bait| bait.left > 0);
    if world.tools.baits.is_empty() {
        return;
    }
    let plumes: Vec<(Vec2, crate::scent::Plume)> = world
        .tools
        .baits
        .iter()
        .map(|bait| {
            (
                bait.pos,
                crate::scent::plume(
                    bait.pos,
                    &world.wind,
                    &world.tuning.wind,
                    &world.tuning.scent,
                ),
            )
        })
        .collect();
    for animal in world.animals.iter_mut() {
        let row = world.tuning.species.of(animal.species);
        if !animal.alive() || animal.state != State::Graze || row.scent <= 0.0 {
            continue;
        }
        let smelt = plumes.iter().find(|(_, plume)| {
            plume
                .nearness(animal.pos)
                .is_some_and(|near| near * tuning.bait_scent * row.scent > 0.0)
        });
        let Some((at, _)) = smelt else {
            continue;
        };
        if animal.pos.distance(*at) > yd(1.5) && animal.goal != Some(*at) {
            animal.goal = Some(*at);
        }
    }
}

/// The traps and the bait on the ground.
pub fn draw(world: &World, d: &mut DrawList) {
    let steel = Color::hex(0x686b7a);
    let dark = Color::hex(0x45475a);
    for (i, trap) in world.tools.traps.iter().enumerate() {
        let points = crate::noise::circle_points(trap.pos, 6.0);
        d.stroke(&points, 1.5, dark).closed().tag("trap", i as u32);
        if trap.sprung {
            d.line(trap.pos - vec2(6.0, 0.0), trap.pos + vec2(6.0, 0.0), steel)
                .tag("trap", i as u32);
        } else {
            for k in 0..6 {
                let angle = k as f32 * std::f32::consts::TAU / 6.0;
                let dir = Vec2::from_angle(angle);
                d.line(trap.pos + dir * 3.0, trap.pos + dir * 6.0, steel)
                    .tag("trap", i as u32);
            }
        }
    }
    for (i, bait) in world.tools.baits.iter().enumerate() {
        d.circle(bait.pos, 3.0, Color::hex(0x7d6449))
            .tag("bait", i as u32);
        d.circle(bait.pos + vec2(-1.0, -1.0), 1.5, Color::hex(0xd99a73))
            .tag("bait", i as u32);
    }
}

/// What must never be true of the supplies.
pub fn check(world: &World) -> Result<(), String> {
    let tuning = &world.tuning.tools;
    let tools = &world.tools;
    if tools.traps_left + tools.traps.len() as u32 > tuning.traps {
        return Err(format!(
            "{} traps left and {} down, of {}",
            tools.traps_left,
            tools.traps.len(),
            tuning.traps
        ));
    }
    if tools.baits_left > tuning.baits || tools.calls_left > tuning.calls {
        return Err("more bait or calls than a hunt starts with".to_string());
    }
    Ok(())
}
