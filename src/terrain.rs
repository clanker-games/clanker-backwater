//! The ground underfoot: what each kind of terrain does to a noise made on it
//! and to the speed of what crosses it (design, "Terrain"), and splashes.
//!
//! A step, a roll or a run on a kind of ground is that much louder or quieter,
//! and the hunter and the land animals that much faster or slower. On water,
//! the shallows or the deep, such a noise is a splash: louder, and heard with an
//! animal's `splash` hearing by anything in or near the water, which is how a
//! gator hears. Shots, blades and squeals are as loud on any ground. The
//! numbers are `[terrain]` in `tuning.toml`, a row a kind.
//!
//! | Ground | Noise | Speed |
//! |---|---|---|
//! | Trail | ×0.8 | |
//! | Grass | ×1.0 | |
//! | Dry brush | ×1.6 | |
//! | Shallows | ×1.5, as a splash | −15% |
//! | Mud | ×0.5 | −40% |
//! | Boardwalk | ×1.4 | +10% |
//!
//! The woods are a wall to the hunter but at their edge, the canopy, where he
//! walks slowly under the trees (`canopy.rs`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::noise::NoiseKind;
use crate::yd;

/// The kinds of ground, one for each kind of cell in the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    Grass,
    Woods,
    /// The deep water: solid to all but the gator.
    Water,
    Shallows,
    Mud,
    Trail,
    Brush,
    Boardwalk,
}

impl Ground {
    /// The ground at a place; off the map, grass.
    pub fn at(map: &Map, at: Vec2) -> Ground {
        match map.cell_at(at).and_then(|cell| map.kind(cell)) {
            Some("woods") => Ground::Woods,
            Some("water") => Ground::Water,
            Some("shallows") => Ground::Shallows,
            Some("mud") => Ground::Mud,
            Some("trail") => Ground::Trail,
            Some("brush") => Ground::Brush,
            Some("boardwalk") => Ground::Boardwalk,
            _ => Ground::Grass,
        }
    }

    /// Water, deep or shallow: a noise of moving there is a splash.
    pub fn wet(self) -> bool {
        matches!(self, Ground::Water | Ground::Shallows)
    }
}

/// One kind of ground's numbers: a noise made on it times `noise`, and a speed
/// across it times `speed`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footing {
    pub noise: f32,
    pub speed: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerrainTuning {
    pub grass: Footing,
    /// The woods, for the animals that walk through them.
    pub woods: Footing,
    /// The shallows, and the deep water for the gator, whose swimming is silent.
    pub shallows: Footing,
    pub mud: Footing,
    pub trail: Footing,
    pub brush: Footing,
    pub boardwalk: Footing,
    /// Yards from water, at most, at which an animal hears a splash with its
    /// `splash` hearing: in the water or next to it.
    pub near_water: f32,
    /// The woods' edge, where the hunter walks under the trees (`canopy.rs`).
    pub canopy: crate::canopy::CanopyTuning,
}

impl TerrainTuning {
    pub fn of(&self, ground: Ground) -> &Footing {
        match ground {
            Ground::Grass => &self.grass,
            Ground::Woods => &self.woods,
            Ground::Water | Ground::Shallows => &self.shallows,
            Ground::Mud => &self.mud,
            Ground::Trail => &self.trail,
            Ground::Brush => &self.brush,
            Ground::Boardwalk => &self.boardwalk,
        }
    }

    /// The speed across the ground at a place, as a part.
    pub fn speed_at(&self, map: &Map, at: Vec2) -> f32 {
        self.of(Ground::at(map, at)).speed
    }
}

/// A noise of moving, made at `at`: its loudness times the ground's, and a
/// splash on water. Any other kind of noise is as it is.
pub fn noise_at(
    map: &Map,
    tuning: &TerrainTuning,
    at: Vec2,
    loudness: f32,
    kind: NoiseKind,
) -> (f32, NoiseKind) {
    if !matches!(
        kind,
        NoiseKind::Step | NoiseKind::Roll | NoiseKind::Stampede
    ) {
        return (loudness, kind);
    }
    let ground = Ground::at(map, at);
    let kind = if ground.wet() {
        NoiseKind::Splash
    } else {
        kind
    };
    (loudness * tuning.of(ground).noise, kind)
}

/// Whether a place is in the water or within `yards` of it: the place itself,
/// and eight places round it at that distance and at half of it.
pub fn near_water(map: &Map, at: Vec2, yards: f32) -> bool {
    if Ground::at(map, at).wet() {
        return true;
    }
    if yards <= 0.0 {
        return false;
    }
    for part in [0.5f32, 1.0] {
        for k in 0..8 {
            let angle = k as f32 * std::f32::consts::FRAC_PI_4;
            let point = at + Vec2::from_angle(angle) * yd(yards * part);
            if Ground::at(map, point).wet() {
                return true;
            }
        }
    }
    false
}

/// The light on the water, cream at its brightest.
const SHINE: Color = Color::hex(0xf2efe0);
/// Water's light shade, for a glint and a ripple.
const GLINT: Color = Color::hex(0x5289b0);
/// The water's middle shade, a ripple as it fades.
const FADE: Color = Color::hex(0x2f5e86);

/// The steps a glint takes to come and go, and the shortest wait between two.
const GLINT_LIFE: u32 = 24;
const GLINT_WAIT: u32 = 110;
/// The steps a ripple spreads for, and the shortest wait between two.
const RIPPLE_LIFE: u32 = 48;
const RIPPLE_WAIT: u32 = 260;

/// The light on the water (art pass): on two cells in three of the water and the
/// shallows a short glint comes and goes, and now and then on the deep a ripple
/// spreads, as if from a fish. Nothing of it is kept: each cell's glint and
/// ripple are where and when the cell's hash and the step say, so the water is
/// the same on every replay and a save holds none of it. Only the cells in
/// `view` are drawn, in whole pixels of the palette.
pub fn draw_shine(map: &Map, view: Rect, tick: u32, d: &mut DrawList) {
    for (cell, kind) in map.cells_in(view) {
        let deep = match kind {
            "water" => true,
            "shallows" => false,
            _ => continue,
        };
        let hash = cell_hash(cell);
        let rect = map.cell_rect(cell);
        let id = cell.row * map.width() + cell.col;
        let spot = |shift: u32, size: f32| {
            (((hash >> shift) % (size as u32).saturating_sub(4).max(1)) + 2) as f32
        };
        let (x, y) = (rect.x + spot(4, rect.w), rect.y + spot(10, rect.h));
        if !hash.is_multiple_of(3) {
            let age = tick.wrapping_add(hash % 997) % (GLINT_WAIT + hash % 90);
            if age < GLINT_LIFE {
                // Out to its widest at the middle of its life, and back.
                let grow = age.min(GLINT_LIFE - 1 - age);
                let half = (1 + grow / 3) as f32;
                d.rect(Rect::new(x - half, y, half * 2.0 + 1.0, 1.0), GLINT)
                    .tag("shine", id);
                if grow + 3 >= GLINT_LIFE / 2 {
                    d.rect(Rect::new(x, y, 1.0, 1.0), SHINE).tag("shine", id);
                }
            }
        }
        if deep && hash.is_multiple_of(5) {
            let age = tick.wrapping_add((hash >> 16) % 991) % (RIPPLE_WAIT + (hash >> 8) % 120);
            if age < RIPPLE_LIFE {
                let r = (2 + age * 5 / RIPPLE_LIFE) as f32;
                let color = if age < RIPPLE_LIFE * 2 / 3 {
                    GLINT
                } else {
                    FADE
                };
                ripple(d, vec2(x, y), r, color, id);
            }
        }
    }
}

/// A ripple of radius `r` about `at`, seen from above and drawn flat, the way
/// pixel art draws a ring on water: a line over and under, a pixel each side.
fn ripple(d: &mut DrawList, at: Vec2, r: f32, color: Color, id: u32) {
    let half = (r / 2.0).floor().max(1.0);
    for y in [at.y - half, at.y + half] {
        d.rect(Rect::new(at.x - r + 1.0, y, r * 2.0 - 1.0, 1.0), color)
            .tag("ripple", id);
    }
    for x in [at.x - r, at.x + r] {
        d.rect(
            Rect::new(x, at.y - half + 1.0, 1.0, half * 2.0 - 1.0),
            color,
        )
        .tag("ripple", id);
    }
}

/// A cell's own number, the same every time: where its glint sits and when.
fn cell_hash(cell: Cell) -> u32 {
    let mut h = cell.col.wrapping_mul(0x9e37_79b1) ^ cell.row.wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h
}
