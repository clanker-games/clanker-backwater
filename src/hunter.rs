//! The hunter: walking, sneaking, sprinting and the roll, stamina and health
//! (design, "The hunter").
//!
//! The arrows or WASD move; Shift sneaks at about half speed; `a` tapped rolls
//! as it is let go, and `a` held past the tap's window sprints. The roll is safe
//! from harm for its first part and loud all through, and one pool of stamina
//! pays for the roll and the sprint and comes back while the hunter walks or
//! stands. The hunter faces the pointer. Each gait makes its noise once a stride.
//! The woods' edge is the canopy, where the hunter walks under the trees at the
//! canopy's speed (`canopy.rs`); deeper woods are a wall.
//! Mud put on at a mud bank (`hunt.rs`) covers the hunter's scent for a while,
//! and the water washes it off (`scent.rs`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::canopy;
use crate::noise::{NoiseKind, Noises};
use crate::terrain::{self, TerrainTuning};
use crate::weapons::{Arms, Weapon};
use crate::{Event, steps, yd};

/// The hunter's box, in pixels, round its middle.
pub const BODY: i32 = 6;

/// Yards from the hunter's middle at which a blow lands.
pub const RADIUS: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HunterTuning {
    /// Yards a second.
    pub walk: f32,
    pub sneak: f32,
    pub sprint: f32,
    /// The speed on a diagonal, as a part of the straight speed on each axis.
    pub diagonal: f32,
    /// The roll: yards a second, its seconds, the seconds of it that are safe,
    /// and the seconds before the next.
    pub roll_speed: f32,
    pub roll_time: f32,
    pub roll_safe: f32,
    pub roll_gap: f32,
    /// Seconds `a` may be held and still roll as it is let go; past it, a sprint.
    pub tap: f32,
    /// The pool, what a roll and a second of sprint cost, what comes back a
    /// second, and the seconds after spending before it starts to.
    pub stamina: f32,
    pub roll_cost: f32,
    pub sprint_cost: f32,
    pub regain: f32,
    pub regain_after: f32,
    /// Hits the hunter takes before dying.
    pub health: u32,
    /// Seconds safe after a hit, and the knock: yards a second, and seconds.
    pub hurt_safe: f32,
    pub knock: f32,
    pub knock_time: f32,
    /// Seconds between footsteps, by gait.
    pub stride_walk: f32,
    pub stride_sneak: f32,
    pub stride_sprint: f32,
    /// Noises, in yards.
    pub noise_walk: f32,
    pub noise_sneak: f32,
    pub noise_sprint: f32,
    pub noise_roll: f32,
}

/// How the hunter is moving.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gait {
    Stand,
    Walk,
    Sneak,
    Sprint,
    Roll,
    Knocked,
    /// In a gator's jaws: still, until a roll breaks free or the death roll ends.
    Held,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hunter {
    pub body: Body,
    /// The way the hunter faces, toward the pointer: radians, −π to π.
    pub aim: f32,
    pub gait: Gait,
    pub stamina: f32,
    pub health: u32,
    /// Hits taken, all told, so an encounter knows whether it cost the hunter.
    pub hurts: u32,
    pub dead: bool,
    /// Steps since dying.
    pub dead_for: u32,
    /// Steps `a` has been held.
    pub a_held: u32,
    /// Steps into the roll, and the steps of it left, and its way.
    pub roll_at: u32,
    pub roll_left: u32,
    pub roll_dir: Vec2,
    /// Steps before the next roll may start.
    pub roll_gap: u32,
    /// Steps of safety left after a hit.
    pub safe: u32,
    /// The knock of a hit, and its steps left.
    pub knock: Vec2,
    pub knock_left: u32,
    /// Steps since the last footstep.
    pub stride: u32,
    /// Steps since stamina was last spent.
    pub rested: u32,
    /// Footsteps taken, for the steps of the drawing.
    pub paces: u32,
    /// Was the hunter moving on a diagonal last step.
    pub diagonal: bool,
    /// The gator whose jaws hold the hunter, in its death roll.
    pub held_by: Option<u32>,
    /// Steps of mud left on the hunter, which cuts the scent.
    pub mud: u32,
    /// The animal whose jaws the hunter last rolled out of (M7: the gator's
    /// or the turtle's), for the journal.
    #[serde(default)]
    pub freed_from: Option<u32>,
    /// A cottonmouth's venom (M7): doses still to come, the steps to the next,
    /// and the steps between them.
    #[serde(default)]
    pub venom: u32,
    #[serde(default)]
    pub venom_in: u32,
    #[serde(default)]
    pub venom_every: u32,
    /// Steps the hunter has been under the trees, up to the canopy's `fade`,
    /// and back down out from under them: how open the ring over him is.
    #[serde(default)]
    pub under: u32,
}

impl Hunter {
    pub fn new(at: Vec2, tuning: &HunterTuning) -> Hunter {
        let mut hunter = Hunter {
            body: Body::new(0, 0, BODY, BODY),
            aim: 0.0,
            gait: Gait::Stand,
            stamina: tuning.stamina,
            health: tuning.health,
            hurts: 0,
            dead: false,
            dead_for: 0,
            a_held: 0,
            roll_at: 0,
            roll_left: 0,
            roll_dir: vec2(1.0, 0.0),
            roll_gap: 0,
            safe: 0,
            knock: Vec2::ZERO,
            knock_left: 0,
            stride: 0,
            rested: 0,
            paces: 0,
            diagonal: false,
            held_by: None,
            mud: 0,
            freed_from: None,
            venom: 0,
            venom_in: 0,
            venom_every: 0,
            under: 0,
        };
        hunter.place(at);
        hunter
    }

    /// Puts the hunter's middle on `at`.
    pub fn place(&mut self, at: Vec2) {
        self.body = Body::new(
            (at.x - BODY as f32 / 2.0).round() as i32,
            (at.y - BODY as f32 / 2.0).round() as i32,
            BODY,
            BODY,
        );
    }

    /// The hunter's middle.
    pub fn pos(&self) -> Vec2 {
        self.body.center()
    }

    /// The way the hunter faces, as a unit vector.
    pub fn facing(&self) -> Vec2 {
        Vec2::from_angle(self.aim)
    }

    /// The hunter's scent as a part: less while muddied up.
    pub fn scent(&self, tuning: &crate::scent::ScentTuning) -> f32 {
        if self.mud > 0 { tuning.mud } else { 1.0 }
    }

    pub fn rolling(&self) -> bool {
        self.roll_left > 0
    }

    /// Whether a blow now would do no harm: the first part of a roll, or just
    /// after a hit.
    pub fn is_safe(&self, tuning: &HunterTuning) -> bool {
        (self.rolling() && self.roll_at < steps(tuning.roll_safe)) || self.safe > 0
    }

    /// Venom in the hunter: `doses` more harms to come, one each `every`
    /// steps. More venom adds to what is left and starts the count again.
    pub fn poison(&mut self, doses: u32, every: u32) {
        self.venom += doses;
        self.venom_every = every.max(1);
        self.venom_in = self.venom_every;
    }

    /// The venom working: a harm when a dose comes due, which nothing makes
    /// safe and which knocks nothing.
    fn venom_step(&mut self, events: &mut Vec<Event>) {
        if self.venom == 0 || self.dead {
            return;
        }
        self.venom_in = self.venom_in.saturating_sub(1);
        if self.venom_in > 0 {
            return;
        }
        self.venom -= 1;
        self.venom_in = self.venom_every;
        self.health = self.health.saturating_sub(1);
        self.hurts += 1;
        events.push(Event::VenomHurt);
        if self.health == 0 {
            self.dead = true;
            self.venom = 0;
            self.held_by = None;
            self.gait = Gait::Knocked;
            events.push(Event::Died);
        } else {
            events.push(Event::Hurt {
                health: self.health,
            });
        }
    }

    /// A blow from `dir`: one health, a knock that way and a moment of safety.
    /// Nothing if the hunter is safe. True if it landed.
    pub fn take_hit(&mut self, dir: Vec2, tuning: &HunterTuning, events: &mut Vec<Event>) -> bool {
        if self.dead || self.is_safe(tuning) {
            return false;
        }
        self.health = self.health.saturating_sub(1);
        self.hurts += 1;
        self.safe = steps(tuning.hurt_safe);
        self.knock = dir.normalized() * yd(tuning.knock);
        self.knock_left = steps(tuning.knock_time);
        self.roll_left = 0;
        if self.health == 0 {
            self.dead = true;
            self.held_by = None;
            self.gait = Gait::Knocked;
            events.push(Event::Died);
        } else {
            events.push(Event::Hurt {
                health: self.health,
            });
        }
        true
    }
}

/// One step of the hunter: aim, the roll and the sprint from `a`, moving, the
/// stamina and the footsteps' noise. The ground underfoot sets the speed and
/// how loud a step or a roll is. Held in a gator's jaws, the hunter cannot move,
/// and a roll, if there is the stamina for it, breaks free.
#[allow(clippy::too_many_arguments)]
pub fn step(
    hunter: &mut Hunter,
    input: &Input,
    prev: &Input,
    map: &Map,
    area: Rect,
    camera: Vec2,
    tuning: &HunterTuning,
    ground: &TerrainTuning,
    noises: &mut Noises,
    events: &mut Vec<Event>,
) {
    // Aim at the pointer, in the world.
    if let Some((px, py)) = input.pointer {
        let to = camera + vec2(px as f32, py as f32) - hunter.pos();
        if to.length() > 1.0 {
            hunter.aim = to.angle();
        }
    }

    let way = vec2(input.axis_x(), input.axis_y());
    let moving = way.x != 0.0 || way.y != 0.0;
    let tap = steps(tuning.tap);

    // `a`: a tap rolls as it is let go; a hold past the tap sprints.
    let mut roll = false;
    if input.a {
        hunter.a_held += 1;
    } else {
        if prev.a && hunter.a_held <= tap {
            roll = true;
        }
        hunter.a_held = 0;
    }
    hunter.safe = hunter.safe.saturating_sub(1);
    hunter.venom_step(events);
    if hunter.dead {
        return;
    }
    // Mud wears off, and the water washes it off at once.
    hunter.mud = hunter.mud.saturating_sub(1);
    if terrain::Ground::at(map, hunter.pos()).wet() {
        hunter.mud = 0;
    }
    hunter.roll_gap = hunter.roll_gap.saturating_sub(1);

    if hunter.held_by.is_some() {
        hunter.knock_left = 0;
        let can = roll && hunter.roll_gap == 0 && hunter.stamina >= tuning.roll_cost;
        if !can {
            hunter.gait = Gait::Held;
            hunter.diagonal = false;
            hunter.rested = 0;
            hunter.stride = steps(tuning.stride_sneak);
            return;
        }
        hunter.freed_from = hunter.held_by;
        hunter.held_by = None;
        events.push(Event::BrokeFree);
    }

    let can_roll = !hunter.rolling() && hunter.knock_left == 0 && hunter.roll_gap == 0;
    if roll && can_roll && hunter.stamina >= tuning.roll_cost {
        hunter.stamina -= tuning.roll_cost;
        hunter.rested = 0;
        hunter.roll_dir = if moving {
            way.normalized()
        } else {
            hunter.facing()
        };
        hunter.roll_at = 0;
        hunter.roll_left = steps(tuning.roll_time);
        let (loudness, kind) = terrain::noise_at(
            map,
            ground,
            hunter.pos(),
            tuning.noise_roll,
            NoiseKind::Roll,
        );
        noises.hunter(hunter.pos(), loudness, kind);
        events.push(Event::Rolled);
        if kind == NoiseKind::Splash {
            let at = hunter.pos();
            events.push(Event::Splashed { x: at.x, y: at.y });
        }
    }

    let sprinting = !hunter.rolling() && moving && hunter.a_held > tap && hunter.stamina > 0.0;
    // Under the trees the hunter goes at the canopy's speed, whatever the gait.
    let footing = if canopy::under(map, hunter.pos()) {
        ground.canopy.speed
    } else {
        ground.speed_at(map, hunter.pos())
    };
    let velocity = if hunter.rolling() {
        hunter.gait = Gait::Roll;
        hunter.roll_at += 1;
        hunter.roll_left -= 1;
        if hunter.roll_left == 0 {
            hunter.roll_gap = steps(tuning.roll_gap);
        }
        hunter.roll_dir * yd(tuning.roll_speed) * footing
    } else if hunter.knock_left > 0 {
        hunter.gait = Gait::Knocked;
        hunter.knock_left -= 1;
        hunter.knock
    } else if moving {
        let (gait, speed) = if sprinting {
            (Gait::Sprint, tuning.sprint)
        } else if input.shift {
            (Gait::Sneak, tuning.sneak)
        } else {
            (Gait::Walk, tuning.walk)
        };
        hunter.gait = gait;
        let diagonal = way.x != 0.0 && way.y != 0.0;
        if diagonal && !hunter.diagonal {
            // The axes step together on a diagonal, not in a zigzag.
            hunter.body.rem.y = hunter.body.rem.x * way.x * way.y;
        }
        hunter.diagonal = diagonal;
        let per_axis = if diagonal {
            yd(speed) * tuning.diagonal
        } else {
            yd(speed)
        };
        way * per_axis * footing
    } else {
        hunter.gait = Gait::Stand;
        hunter.diagonal = false;
        Vec2::ZERO
    };

    canopy::move_body(map, &ground.canopy, &mut hunter.body, velocity * DT);
    keep_inside(&mut hunter.body, area);
    let fade = steps(ground.canopy.fade).max(1);
    hunter.under = if canopy::under(map, hunter.pos()) {
        (hunter.under + 1).min(fade)
    } else {
        hunter.under.saturating_sub(1)
    };

    // Stamina.
    if hunter.gait == Gait::Sprint {
        hunter.stamina = (hunter.stamina - tuning.sprint_cost * DT).max(0.0);
        hunter.rested = 0;
    } else if !hunter.rolling() {
        hunter.rested += 1;
        if hunter.rested > steps(tuning.regain_after) {
            hunter.stamina = (hunter.stamina + tuning.regain * DT).min(tuning.stamina);
        }
    }

    // Footsteps.
    let stride = match hunter.gait {
        Gait::Walk => Some((tuning.stride_walk, tuning.noise_walk)),
        Gait::Sneak => Some((tuning.stride_sneak, tuning.noise_sneak)),
        Gait::Sprint => Some((tuning.stride_sprint, tuning.noise_sprint)),
        _ => None,
    };
    match stride {
        Some((every, loudness)) => {
            hunter.stride += 1;
            if hunter.stride >= steps(every) {
                hunter.stride = 0;
                hunter.paces += 1;
                let (loudness, kind) =
                    terrain::noise_at(map, ground, hunter.pos(), loudness, NoiseKind::Step);
                noises.hunter(hunter.pos(), loudness, kind);
                events.push(Event::Stepped {
                    gait: hunter.gait,
                    ground: terrain::Ground::at(map, hunter.pos()),
                });
            }
        }
        None => hunter.stride = steps(tuning.stride_sneak),
    }
}

/// Keeps a body on the map, whatever a knock or a roll does.
fn keep_inside(body: &mut Body, area: Rect) {
    let min_x = area.x as i32;
    let min_y = area.y as i32;
    let max_x = (area.x + area.w) as i32 - body.w;
    let max_y = (area.y + area.h) as i32 - body.h;
    body.x = body.x.clamp(min_x, max_x);
    body.y = body.y.clamp(min_y, max_y);
}

/// The hunter's shadow, among the frame's shadows.
pub fn draw_shadow(hunter: &Hunter, d: &mut DrawList) {
    d.circle(hunter.pos() + vec2(2.0, 2.0), 5.0, Color::BLACK)
        .blend(Blend::Darker)
        .tag("shadow", 0);
}

/// The hunter, turned to the aim, and the weapon in hand.
pub fn draw(hunter: &Hunter, arms: &Arms, d: &mut DrawList) {
    let pos = hunter.pos();
    let (frame, angle) = match hunter.gait {
        Gait::Roll => (3, hunter.roll_dir.angle()),
        Gait::Walk | Gait::Sneak | Gait::Sprint => (1 + hunter.paces % 2, hunter.aim),
        _ => (0, hunter.aim),
    };
    let dead = hunter.dead;
    let face = hunter.facing();
    if !hunter.rolling() && !dead {
        let side = face.perpendicular() * 2.0;
        match arms.held {
            Weapon::Rifle => {
                let from = pos + face * 2.0 + side;
                let to = pos + face * (15.0 - arms.kick as f32) + side;
                d.stroke(&[from, to], 2.0, Color::hex(0x6b4a33))
                    .tag("weapon", 0);
                d.stroke(
                    &[from + face * 5.0, from + face * 9.0],
                    2.0,
                    Color::hex(0x45475a),
                )
                .tag("weapon", 0);
            }
            Weapon::Shotgun => {
                let from = pos + face * 3.0 + side;
                let to = pos + face * (11.0 - arms.kick as f32) + side;
                d.stroke(&[from, to], 2.0, Color::hex(0x45475a))
                    .tag("weapon", 0);
            }
            Weapon::Revolver => {
                let from = pos + face * 3.0 + side;
                let to = pos + face * (9.0 - arms.kick as f32) + side;
                d.stroke(&[from, to], 2.0, Color::hex(0x1a1c2c))
                    .tag("weapon", 0);
            }
            Weapon::Spear => {
                if arms.spear == crate::spear::Spear::InHand {
                    let from = pos - face * 6.0 + side;
                    let to = pos + face * 14.0 + side;
                    d.stroke(&[from, to], 1.5, Color::hex(0x85603f))
                        .tag("weapon", 0);
                    d.stroke(&[to - face * 3.0, to + face], 2.0, Color::hex(0x9a9ba3))
                        .tag("weapon", 0);
                }
            }
            Weapon::Knife => {
                let reach = if arms.thrust_wind > 0 { 4.0 } else { 6.0 };
                let from = pos + face * 3.0 + side;
                d.stroke(&[from, from + face * reach], 1.5, Color::hex(0x9a9ba3))
                    .tag("weapon", 0);
            }
        }
    }
    if dead {
        d.circle(pos + vec2(3.0, 4.0), 6.0, Color::hex(0x5e1f2e))
            .tag("blood", 0);
    }
    // Blink while safe after a hit.
    if hunter.safe > 0 && (hunter.safe / 4) % 2 == 1 && !dead {
        return;
    }
    d.sprite("hunter", pos)
        .frame(frame)
        .rotate(angle)
        .tag("hunter", 0);
    // Muddied up, the hunter is a shade darker all over.
    if hunter.mud > 0 && !dead {
        d.sprite("hunter", pos)
            .frame(frame)
            .rotate(angle)
            .blend(Blend::Darker)
            .tag("mud", 0);
    }
}
