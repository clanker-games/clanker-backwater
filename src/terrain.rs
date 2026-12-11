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
