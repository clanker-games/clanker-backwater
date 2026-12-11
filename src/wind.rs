//! The wind (design, "Senses" and "Conditions", M4): a direction and a strength
//! set for a hunt, which carries the hunter's scent (`scent.rs`).
//!
//! The wind is rolled when a world begins, so prep shows the wind the hunt will
//! have, and the launch carries it into the swamp. It holds, with at most
//! `shifts` shifts a hunt, each at a time rolled with the wind; a shift turns it
//! by up to `shift_turn` degrees and rolls its strength again, and is announced:
//! the drift on screen surges for `surge` seconds. A dead calm, rolled at
//! `calm`, has no strength, and the scent pools round the hunter.
//!
//! What shows it: the drift, motes of seed and fluff carried across the whole
//! screen with the wind, roughly; and the grass toss on `3`, a pinch of grass
//! thrown up where the hunter stands, which flies off with the wind exactly,
//! or falls round the hunter in a calm. The toss is free and makes no noise.
//!
//! Directions are compass degrees of where the wind blows from, as a forecast
//! gives them: 0 from the north, the top of the map, 90 from the east.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindTuning {
    /// Roll a wind each hunt. Off, every hunt has `from` and `strength`, and
    /// never shifts: for tuning a stalk, and for the tests.
    pub random: bool,
    /// The wind when not rolled: compass degrees it blows from, and its
    /// strength, 0 a dead calm to 1 a full wind.
    pub from: f32,
    pub strength: f32,
    /// A rolled wind: its strength at least and at most, and the chance the
    /// hunt is a dead calm instead.
    pub strengths: [f32; 2],
    pub calm: f32,
    /// Under this strength the wind is a calm: the scent pools in a circle.
    pub calm_below: f32,
    /// Shifts a hunt at most, the seconds into the hunt they may come between,
    /// and the degrees a shift turns the wind at most.
    pub shifts: u32,
    pub shift_between: [f32; 2],
    pub shift_turn: f32,
    /// The drift: yards a second it moves at full wind, yards between its
    /// motes, and the part of the places that hold one.
    pub drift: f32,
    pub drift_cell: f32,
    pub drift_density: f32,
    /// Seconds the drift surges after a shift, and how much faster it goes.
    pub surge: f32,
    pub surge_speed: f32,
    /// The grass toss: yards a second the grass flies at full wind, and the
    /// seconds it is seen.
    pub toss_speed: f32,
    pub toss_time: f32,
}

/// A shift to come: the step of the hunt it comes on, and the wind after it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shift {
    pub at: u32,
    pub from: f32,
    pub strength: f32,
}

/// The wind of a hunt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wind {
    /// Compass degrees it blows from, 0 to 360.
    pub from: f32,
    /// 0 a dead calm to 1 a full wind.
    pub strength: f32,
    /// The shifts still to come, soonest first, and those made.
    pub shifts: Vec<Shift>,
    pub shifted: u32,
    /// Steps of surge left after a shift.
    pub surge: u32,
    /// How far the drift has moved, in pixels, wrapped.
    pub drift: Vec2,
}

/// The salt the wind's own generator takes, so rolling the wind leaves the
/// world's generator, and every scenario built from it, as it was.
const SALT: u64 = 0x5749_4e44;

/// A compass bearing as the way it points on the map: 0 up, 90 right.
pub fn bearing(degrees: f32) -> Vec2 {
    let (sin, cos) = trig::sin_cos(degrees.to_radians());
    vec2(sin, -cos)
}

/// Degrees brought into 0 to 360.
fn degrees(value: f32) -> f32 {
    let value = if value.is_finite() { value } else { 0.0 };
    value.rem_euclid(360.0)
}

impl Wind {
    /// The wind of a hunt from a world's seed: rolled, or as the tuning sets it.
    pub fn roll(seed: u64, tuning: &WindTuning) -> Wind {
        let mut wind = Wind {
            from: degrees(tuning.from),
            strength: tuning.strength.clamp(0.0, 1.0),
            shifts: Vec::new(),
            shifted: 0,
            surge: 0,
            drift: Vec2::ZERO,
        };
        if !tuning.random {
            return wind;
        }
        let mut rng = Rng::new(seed ^ SALT);
        wind.from = rng.range_f32(0.0, 360.0);
        wind.strength = strength(&mut rng, tuning);
        let count = rng.range_i32(0, tuning.shifts as i32 + 1).max(0) as u32;
        let [early, late] = tuning.shift_between;
        let mut times: Vec<u32> = (0..count)
            .map(|_| steps(rng.range_f32(early, late.max(early + 0.1))))
            .collect();
        times.sort_unstable();
        let mut from = wind.from;
        for at in times {
            let turn = rng.range_f32(-tuning.shift_turn, tuning.shift_turn);
            from = degrees(from + turn);
            wind.shifts.push(Shift {
                at,
                from,
                strength: strength(&mut rng, tuning),
            });
        }
        wind
    }

    /// The way it blows, as a unit vector: downwind.
    pub fn blow(&self) -> Vec2 {
        -bearing(self.from)
    }

    /// Whether it is a calm, and the scent pools.
    pub fn calm(&self, tuning: &WindTuning) -> bool {
        self.strength < tuning.calm_below
    }

    /// One step of the hunt: a shift that is due, and the drift.
    pub fn step(&mut self, tick: u32, tuning: &WindTuning, events: &mut Vec<Event>) {
        if let Some(next) = self.shifts.first()
            && tick >= next.at
        {
            let next = self.shifts.remove(0);
            self.from = next.from;
            self.strength = next.strength;
            self.shifted += 1;
            self.surge = steps(tuning.surge);
            events.push(Event::WindShifted {
                from: self.from,
                strength: self.strength,
            });
        }
        self.surge = self.surge.saturating_sub(1);
        let mut speed = yd(tuning.drift) * self.strength;
        if self.surge > 0 {
            speed *= tuning.surge_speed;
        }
        let wrap = yd(tuning.drift_cell).max(1.0) * 64.0;
        let moved = self.drift + self.blow() * speed * DT;
        self.drift = vec2(moved.x.rem_euclid(wrap), moved.y.rem_euclid(wrap));
    }

    /// The wind in words, as prep gives it: `FROM THE NE, STEADY`.
    pub fn words(&self, tuning: &WindTuning) -> String {
        if self.calm(tuning) {
            return "DEAD CALM".to_string();
        }
        const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
        let point = POINTS[((self.from + 22.5) / 45.0) as usize % 8];
        let strength = if self.strength < 0.4 {
            "LIGHT"
        } else if self.strength < 0.75 {
            "STEADY"
        } else {
            "STRONG"
        };
        format!("FROM THE {point}, {strength}")
    }
}

fn strength(rng: &mut Rng, tuning: &WindTuning) -> f32 {
    if rng.chance(tuning.calm) {
        return 0.0;
    }
    let [low, high] = tuning.strengths;
    rng.range_f32(low, high.max(low + 0.001)).clamp(0.0, 1.0)
}

/// A number from a place and a salt, 0 to 1, the same every time.
fn hash(x: i64, y: i64, salt: u32) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ u64::from(salt).wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// The drift: a mote of seed or fluff in some places of a grid that moves with
/// the wind, each fading in and out on its own time. Drawn in the world, over
/// the ground and the figures. Twice as many show while the wind surges.
pub fn draw_drift(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.wind;
    let wind = &world.wind;
    let cell = yd(tuning.drift_cell).max(4.0);
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let view = Rect::new(world.camera.x, world.camera.y, w as f32, h as f32);
    let origin = vec2(view.x, view.y) - wind.drift;
    let first = vec2((origin.x / cell).floor(), (origin.y / cell).floor());
    let across = (view.w / cell) as i64 + 2;
    let down = (view.h / cell) as i64 + 2;
    let density = if wind.surge > 0 {
        (tuning.drift_density * 2.0).min(1.0)
    } else {
        tuning.drift_density
    };
    let color = Color::hex(0xf2efe0);
    for j in 0..down {
        for i in 0..across {
            let cx = first.x as i64 + i;
            let cy = first.y as i64 + j;
            if hash(cx, cy, 1) >= density {
                continue;
            }
            // In a calm a mote hangs and wobbles a little.
            let wobble = (world.tick as f32 / 60.0 + hash(cx, cy, 4) * 6.0) * 0.9;
            let sway = vec2(trig::sin(wobble), trig::cos(wobble * 0.7)) * 1.5;
            let at = vec2(cx as f32 * cell, cy as f32 * cell)
                + vec2(hash(cx, cy, 2), hash(cx, cy, 3)) * cell
                + wind.drift
                + sway;
            // Each fades in and out over its own few seconds.
            let period = 240.0 + hash(cx, cy, 5) * 240.0;
            let phase = ((world.tick as f32 + hash(cx, cy, 6) * period) % period) / period;
            let alpha = (1.0 - (phase * 2.0 - 1.0).abs()) * 150.0;
            if alpha < 12.0 {
                continue;
            }
            d.rect(
                Rect::new(at.x, at.y, 2.0, 1.0),
                color.with_alpha(alpha as u8),
            )
            .tag("drift", 0);
        }
    }
}

/// The grass toss: a pinch of grass, thrown from where the hunter stands, that
/// flies with the wind at its speed, or falls round the hunter in a calm.
pub const GRASS: Emitter = Emitter {
    count: 14,
    life: 90,
    speed: 0.0,
    angle: 0.0,
    spread: 0.3,
    gravity: 0.0,
    size: 2.0,
    color: Color::hex(0xe8b83f),
    fade: true,
};

/// `3` tossed: a burst of grass that shows the wind where the hunter stands.
/// Free, silent, and not while rolling or held.
pub fn toss(world: &mut World, pressed: &Input, events: &mut Vec<Event>) {
    if !pressed.digit(3) {
        return;
    }
    let hunter = &world.hunter;
    if hunter.dead || hunter.rolling() || hunter.held_by.is_some() {
        return;
    }
    let tuning = &world.tuning.wind;
    let wind = &world.wind;
    let mut emitter = GRASS;
    emitter.life = steps(tuning.toss_time);
    if wind.calm(tuning) {
        emitter.speed = yd(1.0);
        emitter.spread = std::f32::consts::TAU;
    } else {
        emitter.speed = yd(tuning.toss_speed * wind.strength);
        emitter.angle = wind.blow().angle();
    }
    let at = hunter.pos();
    let seed = world.tick;
    world.bursts.push(Burst::new(emitter, at, world.tick, seed));
    events.push(Event::Tossed);
}

/// What must never be true of the wind.
pub fn check(world: &World) -> Result<(), String> {
    let wind = &world.wind;
    if !(0.0..=1.0).contains(&wind.strength) || !(0.0..360.0).contains(&wind.from) {
        return Err(format!(
            "the wind blows from {} at {}",
            wind.from, wind.strength
        ));
    }
    Ok(())
}
