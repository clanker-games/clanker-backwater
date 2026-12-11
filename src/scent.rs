//! Scent: the third channel an animal senses (design, "Senses", M4).
//!
//! The hunter gives off scent, and the wind shapes it. With wind it is a
//! narrow cone downwind of the hunter, `plume` yards long at full wind and
//! shorter in a lighter one, `angle` degrees to either side of the wind and
//! `base` yards wide where the hunter stands: danger one way, safe the other
//! three. In a calm it pools in a circle of `pool` yards round the hunter, with
//! no safe side. The test is one of a point against that cone or circle, made
//! once an animal a step: no history, no trail on the ground.
//!
//! An animal with a nose (its row's `scent`) inside the plume builds
//! awareness, its `nose`, from 0 to 1: `build` a second times its `scent`,
//! times how near it is along the plume, no less than `far` of the most at the
//! plume's end, times the hunter's own scent (`mud` while muddied up). Out of
//! it the awareness drains at `drain` a second. At `alert` the animal goes on
//! alert with its nose up, facing up the wind; at `react` it reacts, a deer by
//! running from the scent and a hog by walking up the wind to find the hunter.
//! So a moment upwind of a deer can be got away with, and loitering there
//! cannot. The ambushers, the gator among them, have a `scent` of 0 and do not
//! smell at all.
//!
//! Mudding up: `b` on mud (`hunt.rs`) covers the hunter for `mud_time`
//! seconds, scent at `mud` of itself; walking or rolling in the water washes
//! it off.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::wind::{Wind, WindTuning};
use crate::yd;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScentTuning {
    /// Yards the plume reaches at full wind, degrees to each side of the wind,
    /// and yards wide at the hunter.
    pub plume: f32,
    pub angle: f32,
    pub base: f32,
    /// Yards the scent pools round the hunter in a calm.
    pub pool: f32,
    /// Awareness gained a second at the hunter by a nose of 1, the part of it
    /// gained at the plume's end, and awareness lost a second out of the plume.
    pub build: f32,
    pub far: f32,
    pub drain: f32,
    /// Awareness at which an animal goes on alert, nose up, and reacts.
    pub alert: f32,
    pub react: f32,
    /// Yards up the wind from itself that an animal takes the scent to come from.
    pub source: f32,
    /// Mud: the hunter's scent as a part, the seconds it lasts, and the noise
    /// of mudding up.
    pub mud: f32,
    pub mud_time: f32,
    pub mud_noise: f32,
}

/// The plume as it is: a cone along `blow`, or a pool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plume {
    /// From `from`, along `blow`, `length` pixels long, half its angle's
    /// tangent, and `base` pixels to each side at the hunter.
    Cone {
        from: Vec2,
        blow: Vec2,
        length: f32,
        slope: f32,
        base: f32,
    },
    /// Round `from`, `radius` pixels.
    Pool { from: Vec2, radius: f32 },
}

/// The hunter's plume where the hunter stands, in this wind.
pub fn plume(hunter: Vec2, wind: &Wind, wind_tuning: &WindTuning, tuning: &ScentTuning) -> Plume {
    if wind.calm(wind_tuning) {
        return Plume::Pool {
            from: hunter,
            radius: yd(tuning.pool),
        };
    }
    Plume::Cone {
        from: hunter,
        blow: wind.blow(),
        length: yd(tuning.plume * wind.strength).max(yd(tuning.pool)),
        slope: trig::tan(tuning.angle.to_radians()),
        base: yd(tuning.base) / 2.0,
    }
}

impl Plume {
    /// How near the plume's source a point is, 1 at the hunter to 0 at its
    /// end, or nothing if the point is out of it.
    pub fn nearness(&self, point: Vec2) -> Option<f32> {
        match *self {
            Plume::Pool { from, radius } => {
                let distance = point.distance(from);
                (distance <= radius).then(|| 1.0 - distance / radius.max(1.0))
            }
            Plume::Cone {
                from,
                blow,
                length,
                slope,
                base,
            } => {
                let to = point - from;
                let along = to.dot(blow);
                if along < 0.0 || along > length {
                    return None;
                }
                let side = (to.x * blow.y - to.y * blow.x).abs();
                (side <= base + along * slope).then(|| 1.0 - along / length.max(1.0))
            }
        }
    }

    /// Its outline, for the debug layer and the tuning switch.
    pub fn outline(&self) -> Vec<Vec2> {
        match *self {
            Plume::Pool { from, radius } => crate::noise::circle_points(from, radius),
            Plume::Cone {
                from,
                blow,
                length,
                slope,
                base,
            } => {
                let side = blow.perpendicular();
                let end = from + blow * length;
                let wide = base + length * slope;
                vec![
                    from + side * base,
                    end + side * wide,
                    end - side * wide,
                    from - side * base,
                ]
            }
        }
    }
}

/// An animal's awareness after one step: `nose` is its keenness, `nearness`
/// where it stands in the plume if it is in it, `hunter` the hunter's own
/// scent as a part.
pub fn breathe(
    awareness: f32,
    nose: f32,
    nearness: Option<f32>,
    hunter: f32,
    tuning: &ScentTuning,
) -> f32 {
    let next = match nearness {
        Some(near) if nose > 0.0 && hunter > 0.0 => {
            let near = tuning.far + (1.0 - tuning.far) * near.clamp(0.0, 1.0);
            awareness + tuning.build * nose * near * hunter * DT
        }
        _ => awareness - tuning.drain * DT,
    };
    next.clamp(0.0, 1.0)
}

/// Where an animal takes the scent to come from: `source` yards up the wind
/// from itself, or the hunter in a calm, where it has no direction.
pub fn source(
    at: Vec2,
    hunter: Vec2,
    wind: &Wind,
    wind_tuning: &WindTuning,
    tuning: &ScentTuning,
) -> Vec2 {
    if wind.calm(wind_tuning) {
        hunter
    } else {
        at - wind.blow() * yd(tuning.source)
    }
}
