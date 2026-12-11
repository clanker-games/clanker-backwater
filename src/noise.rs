//! Noise: one of the three channels an animal senses (design, "Senses").
//!
//! Every act that matters puts a noise on one list: a place, a loudness and a
//! kind. A noise's loudness is a number of yards, how far off it is heard at
//! full strength by an animal of ordinary hearing. An animal at a distance hears
//! `hearing × loudness × (1 − distance ÷ (2 × loudness))`, nothing past twice
//! the loudness, and answers by its row: under `faint` it hears nothing that
//! matters, from `faint` it goes on alert, from `clear` it commits, and from
//! `loud` it reacts as to a shot.
//!
//! The noises of a step are heard in that step, in the order they were made. A
//! noise an animal makes, the stampede of a herd in flight or a squeal, is heard
//! from the next step. Each noise is drawn as a ring that spreads to its
//! loudness and fades. The ground a step, a roll or a run is made on changes
//! its loudness, and on water makes it a splash (`terrain.rs`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{steps, yd};

/// The kinds of noise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoiseKind {
    Step,
    Roll,
    Shot,
    Knife,
    Stampede,
    Squeal,
    /// A step, a roll or a run in the water (M2): louder, and heard with the
    /// `splash` hearing of anything in or near the water.
    Splash,
    /// The call, a noise made on purpose, and a trap springing (M7). Neither
    /// is taken for the hunter.
    Call,
    Trap,
}

/// One noise, made this step or the last.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Noise {
    pub pos: Vec2,
    /// Yards.
    pub loudness: f32,
    pub kind: NoiseKind,
    /// The hunter made it: an animal that answers it is in an encounter.
    pub by_hunter: bool,
    /// The animal that made it, which does not hear its own.
    pub by_animal: Option<u32>,
}

/// A noise as it is drawn: a ring spreading from where it was made.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ring {
    pub pos: Vec2,
    pub loudness: f32,
    pub kind: NoiseKind,
    /// The step it was made on.
    pub start: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Noises {
    /// The noises heard this step.
    pub list: Vec<Noise>,
    /// Noises made during the animals' turn, heard from the next step.
    pub next: Vec<Noise>,
    /// The rings still spreading.
    pub rings: Vec<Ring>,
    /// The steps counted, for the rings.
    pub tick: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoiseTuning {
    /// Strengths heard, in yards: alert from `faint`, commit from `clear`,
    /// react as to a shot from `loud`.
    pub faint: f32,
    pub clear: f32,
    pub loud: f32,
    /// Seconds a ring takes to spread to its loudness.
    pub ring_time: f32,
    /// The most yards a ring is drawn out to, so a shot's ring stays on screen.
    pub ring_most: f32,
}

impl Noises {
    /// Starts a step: last step's animal noises become this step's list, and
    /// finished rings go.
    pub fn begin_step(&mut self, tuning: &NoiseTuning) {
        self.tick += 1;
        self.list = std::mem::take(&mut self.next);
        let life = steps(tuning.ring_time);
        let now = self.tick;
        self.rings
            .retain(|ring| now.saturating_sub(ring.start) < life);
    }

    /// A noise of the hunter's, heard this step.
    pub fn hunter(&mut self, pos: Vec2, loudness: f32, kind: NoiseKind) {
        self.push(
            Noise {
                pos,
                loudness,
                kind,
                by_hunter: true,
                by_animal: None,
            },
            false,
        );
    }

    /// A noise that is nobody's (M7): the call where it was thrown, a trap
    /// springing. Heard this step, and no animal that answers it is in an
    /// encounter for it.
    pub fn decoy(&mut self, pos: Vec2, loudness: f32, kind: NoiseKind) {
        self.push(
            Noise {
                pos,
                loudness,
                kind,
                by_hunter: false,
                by_animal: None,
            },
            false,
        );
    }

    /// A noise of an animal's, heard from the next step.
    pub fn animal(&mut self, id: u32, pos: Vec2, loudness: f32, kind: NoiseKind) {
        self.push(
            Noise {
                pos,
                loudness,
                kind,
                by_hunter: false,
                by_animal: Some(id),
            },
            true,
        );
    }

    fn push(&mut self, noise: Noise, next: bool) {
        if noise.loudness <= 0.0 {
            return;
        }
        self.rings.push(Ring {
            pos: noise.pos,
            loudness: noise.loudness,
            kind: noise.kind,
            start: self.tick,
        });
        if next {
            self.next.push(noise);
        } else {
            self.list.push(noise);
        }
    }
}

/// The strength `hearing` hears `noise` with at `at`, in yards.
pub fn heard(noise: &Noise, at: Vec2, hearing: f32) -> f32 {
    let distance = noise.pos.distance(at) / yd(1.0);
    let falloff = 1.0 - distance / (2.0 * noise.loudness);
    (hearing * noise.loudness * falloff).max(0.0)
}

/// The colors of the rings: the hunter's pale, a shot's brightest, the
/// animals' warm.
fn ring_color(kind: NoiseKind) -> Color {
    match kind {
        NoiseKind::Step | NoiseKind::Knife => Color::hex(0xf2efe0),
        NoiseKind::Roll => Color::hex(0xe8b83f),
        NoiseKind::Shot => Color::hex(0xf2efe0),
        NoiseKind::Stampede => Color::hex(0xa08257),
        NoiseKind::Squeal => Color::hex(0xd4594a),
        NoiseKind::Splash => Color::hex(0x5289b0),
        NoiseKind::Call => Color::hex(0x9ad06f),
        NoiseKind::Trap => Color::hex(0xd4594a),
    }
}

/// The points round a circle, enough for its size.
pub fn circle_points(center: Vec2, radius: f32) -> Vec<Vec2> {
    let count = ((radius * 0.6) as usize).clamp(12, 96);
    (0..count)
        .map(|i| {
            let angle = i as f32 / count as f32 * std::f32::consts::TAU;
            center + Vec2::from_angle(angle) * radius
        })
        .collect()
}

/// Every ring, spread by its age and faded toward its end.
pub fn draw(noises: &Noises, _tick: u32, tuning: &NoiseTuning, d: &mut DrawList) {
    let life = steps(tuning.ring_time) as f32;
    for (i, ring) in noises.rings.iter().enumerate() {
        let age = noises.tick.saturating_sub(ring.start) as f32;
        let t = ((age + 1.0) / life).min(1.0);
        let radius = yd(ring.loudness.min(tuning.ring_most)) * t;
        if radius < 2.0 {
            continue;
        }
        let alpha = (150.0 * (1.0 - t)) as u8 + 20;
        let width = if ring.kind == NoiseKind::Shot {
            2.0
        } else {
            1.0
        };
        d.stroke(
            &circle_points(ring.pos, radius),
            width,
            ring_color(ring.kind).with_alpha(alpha),
        )
        .closed()
        .tag("noise", i as u32);
    }
}
