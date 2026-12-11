//! The camera: it follows the hunter, leans a little toward where the hunter
//! aims, so more of the clearing shows ahead, slides toward the pointer while
//! the rifle's scope is up, and never shows past the map's edge (design, "On
//! Clanker Engine").

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{World, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraTuning {
    /// Yards the view leans toward the aim.
    pub lead: f32,
    /// The part of the way to where it should be that the view goes each step.
    pub follow: f32,
}

/// Where the view's top-left should be with the hunter at `pos`: the hunter
/// in the middle, leaned toward the aim and slid by the scope, kept on the map.
pub fn target(world: &World, pos: Vec2) -> Vec2 {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let center = pos + world.hunter.facing() * yd(world.tuning.camera.lead) + world.arms.scope;
    let area = world.map_rect();
    let x = (center.x - w / 2.0).clamp(area.x, (area.x + area.w - w).max(area.x));
    let y = (center.y - h / 2.0).clamp(area.y, (area.y + area.h - h).max(area.y));
    vec2(x, y)
}

/// One step of the view toward its target; the camera is the view in whole
/// pixels, so the art stays on the grid.
pub fn follow(world: &mut World) {
    let to = target(world, world.hunter.pos());
    let part = world.tuning.camera.follow.clamp(0.0, 1.0);
    world.view = world.view + (to - world.view) * part;
    world.camera = vec2(world.view.x.round(), world.view.y.round());
}
