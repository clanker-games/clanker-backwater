//! The animals' shared body: the species' rows, the one state machine, the
//! senses, moving, harm, and drawing (design, "Animals" and "Senses").
//!
//! Every decision comes from three channels: distance, noise and scent
//! (`scent.rs`, M4). A splash is heard with the `splash` hearing of an animal in or
//! near the water, its `hearing` elsewhere. Each species has three rings round itself, in yards: inside `aware`
//! it goes on alert and knows where the hunter is, inside `react` it commits, to
//! flee or to charge by its kind, and inside `attack` its own move is on. A deer
//! grazing with its head down sees by its rings times `head_down_rings`, so a
//! hunter who moves only while its head is down, and quietly, can reach it.
//!
//! The states are one machine for all: grazing (unaware), alert, flight,
//! investigating, squaring up (the warning before a charge), the charge, the
//! recover after it, the gator's death roll, and dead. What each species does in
//! them is in `deer.rs`, `hog.rs` and `gator.rs`; this file holds what they
//! share. Every animal at a run, in flight, charging or hurrying to a noise, is
//! a noise by its `stampede`, a splash in the water.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::hunter::{Hunter, HunterTuning};
use crate::noise::{self, NoiseKind, NoiseTuning, Noises};
use crate::scent::{self as smell, ScentTuning};
use crate::terrain::{self, TerrainTuning};
use crate::trophies::{Outcome, Trophy};
use crate::weapons::Weapon;
use crate::wind::{Wind, WindTuning};
use crate::{Event, World, deer, gator, hog, steps, yd};

/// The species so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Deer,
    Hog,
    Gator,
    /// The swamp rabbit (M4): a plant eater like the deer, small and jumpy.
    Rabbit,
    /// The cottonmouth and the snapping turtle (M7): ambushers, as the gator
    /// is, by the water's edge.
    Cottonmouth,
    Turtle,
}

impl Species {
    pub const ALL: [Species; 6] = [
        Species::Deer,
        Species::Hog,
        Species::Gator,
        Species::Rabbit,
        Species::Cottonmouth,
        Species::Turtle,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Species::Deer => "deer",
            Species::Hog => "hog",
            Species::Gator => "gator",
            Species::Rabbit => "rabbit",
            Species::Cottonmouth => "cottonmouth",
            Species::Turtle => "turtle",
        }
    }

    /// Whether it lies in wait by the water and thinks as the gator does
    /// (`gator.rs`): the gator, the cottonmouth and the turtle.
    pub fn ambusher(self) -> bool {
        matches!(
            self,
            Species::Gator | Species::Cottonmouth | Species::Turtle
        )
    }
}

/// One species' row (design, the species table). Distances in yards, times in
/// seconds, speeds in yards a second.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesTuning {
    pub hearing: f32,
    /// Its hearing of a splash while it is in or near the water.
    pub splash: f32,
    /// Its nose: how fast it smells the hunter in the plume. 0 smells nothing,
    /// as the ambushers.
    pub scent: f32,
    /// How much it keeps its nose to the wind while it wanders, 0 any way to 1
    /// straight into it, times the wind's strength.
    pub upwind: f32,
    pub aware: f32,
    pub react: f32,
    pub attack: f32,
    /// From 0.5 up, the animal comes at what alarms it rather than run.
    pub aggression: f32,
    pub hp: f32,
    pub rep: u32,
    /// Dollars its meat and hide fetch at the launch.
    pub cash: u32,
    /// Dollars its tag costs, bought once at prep, and the reputation the
    /// Warden wants first (M5). A tag of 0 comes with the license.
    pub tag: u32,
    pub tag_rep: u32,
    /// How long its move is shown before it starts, and how long it is open
    /// after; a stun is the recover after a charge into something solid.
    pub telegraph: f32,
    pub recover: f32,
    pub stun: f32,
    pub walk: f32,
    pub trot: f32,
    pub run: f32,
    pub charge: f32,
    /// Yards a charge runs on past where the hunter stood.
    pub overshoot: f32,
    /// Yards from its middle at which a blow or a shot lands.
    pub radius: f32,
    /// The rings while its head is down, as a part of them.
    pub head_down_rings: f32,
    /// Seconds with the head down grazing, and up looking round, at least and
    /// at most.
    pub graze: [f32; 2],
    pub look: [f32; 2],
    /// Seconds on alert before an omnivore goes to look, and before an alert
    /// with nothing new calms down.
    pub alert_time: f32,
    pub calm: f32,
    pub flee_time: f32,
    pub investigate_time: f32,
    /// Radians a second it turns.
    pub turn: f32,
    /// Yards it wanders from where it grazes.
    pub wander: f32,
    /// The noise of it in flight, yards, and seconds between; its squeal when hurt.
    pub stampede: f32,
    pub stampede_every: f32,
    pub squeal: f32,
    /// Harm taken from in front, as a part: the hog is armored head on.
    pub armor_front: f32,
    /// Harm taken in the side while it recovers, as a part: the gator's weak
    /// spot is its flank, open after its lunge.
    pub flank: f32,
    /// Yards from the water it goes up the bank, at most: the gator's. A land
    /// animal has 0 and never enters the deep water.
    pub land_reach: f32,
    /// Seconds a bite holds the hunter in the death roll before its second
    /// bite: the gator's, and the turtle's grip (M7). 0 holds nothing.
    pub hold: f32,
    /// Whether its hold rolls over and over, as the gator's does; the turtle
    /// only hangs on.
    #[serde(default)]
    pub spins: bool,
    /// The cottonmouth's venom (M7): hits its bite does, slowly, one each
    /// `venom_every` seconds after it. 0 is no venom, and the bite is a plain
    /// hit.
    #[serde(default)]
    pub venom: u32,
    #[serde(default)]
    pub venom_every: f32,
    /// Ways of acting a variant switches on (`daytime.rs`, M6): lying up in
    /// cover and not wandering; the gator out on the bank in the sun; running
    /// at what would only put it on alert. Off in every row as it stands.
    #[serde(default)]
    pub bedded: bool,
    #[serde(default)]
    pub basking: bool,
    #[serde(default)]
    pub skittish: bool,
    /// A notable's (M8, `trophies.rs`): it runs at its first alert, off the
    /// map for good if it had noticed the hunter.
    #[serde(default)]
    pub wary: bool,
    /// The named three's twists (M8): Ol' Tusker's first charge pulls up
    /// after `feint` yards; Old Deacon goes under for `dive` seconds, at most
    /// once each `dive_every`, and drags the hunter in his roll toward the
    /// deep water at `drag` yards a second. 0 is none of these.
    #[serde(default)]
    pub feint: f32,
    #[serde(default)]
    pub dive: f32,
    #[serde(default)]
    pub dive_every: f32,
    #[serde(default)]
    pub drag: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesTable {
    pub deer: SpeciesTuning,
    pub hog: SpeciesTuning,
    pub gator: SpeciesTuning,
    pub rabbit: SpeciesTuning,
    pub cottonmouth: SpeciesTuning,
    pub turtle: SpeciesTuning,
    /// Seconds a body stays in the clearing.
    pub body_time: f32,
}

impl SpeciesTable {
    pub fn of(&self, species: Species) -> &SpeciesTuning {
        match species {
            Species::Deer => &self.deer,
            Species::Hog => &self.hog,
            Species::Gator => &self.gator,
            Species::Rabbit => &self.rabbit,
            Species::Cottonmouth => &self.cottonmouth,
            Species::Turtle => &self.turtle,
        }
    }

    pub fn of_mut(&mut self, species: Species) -> &mut SpeciesTuning {
        match species {
            Species::Deer => &mut self.deer,
            Species::Hog => &mut self.hog,
            Species::Gator => &mut self.gator,
            Species::Rabbit => &mut self.rabbit,
            Species::Cottonmouth => &mut self.cottonmouth,
            Species::Turtle => &mut self.turtle,
        }
    }
}

/// What an animal is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Unaware: grazing, rooting, looking round, wandering.
    Graze,
    /// Head up, still, facing what it noticed.
    Alert,
    Flee,
    /// Going to the last noise, or to the hunter it saw.
    Investigate,
    /// The warning: it faces the hunter, lowers its head and paws.
    SquareUp,
    Charge,
    /// After its move: still, and open.
    Recover,
    /// The gator's: the hunter in its jaws, it rolls, and bites again at the end
    /// unless the hunter rolls free.
    DeathRoll,
    Dead,
}

impl State {
    /// Whether the animal knows nothing of the hunter.
    pub fn unaware(self) -> bool {
        self == State::Graze
    }
}

/// Why an animal last changed what it was doing, for the journal (M5) to
/// say what it was seen to do and from how far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    #[default]
    Nothing,
    /// The hunter inside a ring.
    Sight,
    Noise,
    Scent,
    /// A blow or a shot that landed.
    Harm,
}

/// What it noticed: why, the hunter's yards then, the noise's kind and maker,
/// and whether its rings were at their full size (its head up).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub why: Why,
    pub yards: f32,
    pub kind: Option<NoiseKind>,
    pub by: Option<u32>,
    pub full: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animal {
    pub id: u32,
    pub species: Species,
    pub pos: Vec2,
    /// Radians, −π to π.
    pub heading: f32,
    pub state: State,
    /// Steps in the state.
    pub timer: u32,
    /// Steps the state lasts, where it has a length.
    pub until: u32,
    pub hp: f32,
    pub head_down: bool,
    /// Steps before the head goes up or down.
    pub head_in: u32,
    /// What it attends to: the hunter it saw, the noise it heard, or what it runs from.
    pub target: Vec2,
    /// Where it wanders to, while grazing.
    pub goal: Option<Vec2>,
    /// In flight off the map, for good.
    pub leaving: bool,
    /// Going to look at a loud noise at a run.
    pub hurried: bool,
    pub charge_dir: Vec2,
    /// Pixels the charge has left.
    pub charge_left: f32,
    /// Steps its last warning was shown.
    pub shown: u32,
    /// Its recover is a stun.
    pub stunned: bool,
    /// The encounter: from its first alert at the hunter to its death.
    pub encounter: bool,
    /// The hunter's hits taken when the encounter began.
    pub hurts_at: u32,
    /// The loudest weapon fired in the encounter.
    pub loudest: Option<Weapon>,
    pub stampede_in: u32,
    /// Where it lives: the gator's place in the pond, where it goes back to.
    pub home: Vec2,
    /// Steps it keeps still, holding as the gator does at a shot.
    pub still: u32,
    /// Its death, once it is a body: what it earned and how.
    pub kill: Option<Kill>,
    /// Its awareness of the hunter by scent, 0 to 1 (`scent.rs`).
    pub nose: f32,
    /// On alert, or going to look, by scent: its nose up, into the wind.
    pub sniffing: bool,
    /// Why it last changed state (M5's journal reads it).
    pub notice: Notice,
    /// The part of its last blow that landed: under 1 on armor, over 1 on an
    /// open flank.
    pub struck: f32,
    /// Enraged (M7, `regions.rs`): deep in a region, its row under the
    /// `enraged` variant, scarred and muddy to look at.
    #[serde(default)]
    pub enraged: bool,
    /// A notable or one of the named three (M8, `trophies.rs`), and one of
    /// the Widow's brood.
    #[serde(default)]
    pub trophy: Option<Trophy>,
    #[serde(default)]
    pub brood: bool,
    /// Ol' Tusker's feint (M8): made, and the charge in hand is it.
    #[serde(default)]
    pub feinted: bool,
    #[serde(default)]
    pub feinting: bool,
    /// Old Deacon's dive (M8): steps left under the water, where he comes
    /// up, and steps before he may go under again.
    #[serde(default)]
    pub under: u32,
    #[serde(default)]
    pub rise: Option<Vec2>,
    #[serde(default)]
    pub dive_in: u32,
    /// Where the hunter is held, against the gator, in a roll that drags.
    #[serde(default)]
    pub grip: Vec2,
    /// How a hit shows (`impact.rs`): steps of its cream flash, the shove
    /// still to come and its steps, steps of its stagger, the part of its
    /// speed it goes at, whether it limps, and a lameness from a leg hit that
    /// holds its speed down for good (1 when sound).
    #[serde(default)]
    pub flash: u32,
    #[serde(default)]
    pub knock: Vec2,
    #[serde(default)]
    pub knock_left: u32,
    #[serde(default)]
    pub stagger: u32,
    #[serde(default = "one")]
    pub pace: f32,
    #[serde(default)]
    pub limping: bool,
    #[serde(default = "one")]
    pub lame: f32,
    /// Hit points a second it bleeds, from a rifle shot placed in its gut
    /// (`shot_view.rs`), and what it has bled toward the next hit point.
    #[serde(default)]
    pub bleed: f32,
    #[serde(default)]
    pub bled: f32,
}

fn one() -> f32 {
    1.0
}

/// A kill: the reputation it earned, by the loudest weapon of its encounter,
/// and whether the hunter took no harm in it. The body carries it until it is
/// taken into the haul (`hunt.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kill {
    pub rep: u32,
    pub weapon: Weapon,
    pub clean: bool,
    /// Killed with no tag for its species: poaching (M5, `tags.rs`).
    pub poached: bool,
}

impl Animal {
    pub fn new(id: u32, species: Species, pos: Vec2, heading: f32, row: &SpeciesTuning) -> Animal {
        Animal {
            id,
            species,
            pos,
            heading,
            state: State::Graze,
            timer: 0,
            until: 0,
            hp: row.hp,
            head_down: true,
            head_in: steps(row.graze[0]),
            target: pos,
            goal: None,
            leaving: false,
            hurried: false,
            charge_dir: Vec2::from_angle(heading),
            charge_left: 0.0,
            shown: 0,
            stunned: false,
            encounter: false,
            hurts_at: 0,
            loudest: None,
            stampede_in: 0,
            home: pos,
            still: 0,
            kill: None,
            nose: 0.0,
            sniffing: false,
            notice: Notice::default(),
            struck: 1.0,
            enraged: false,
            trophy: None,
            brood: false,
            feinted: false,
            feinting: false,
            under: 0,
            rise: None,
            dive_in: 0,
            grip: Vec2::ZERO,
            flash: 0,
            knock: Vec2::ZERO,
            knock_left: 0,
            stagger: 0,
            pace: 1.0,
            limping: false,
            lame: 1.0,
            bleed: 0.0,
            bled: 0.0,
        }
    }

    pub fn alive(&self) -> bool {
        self.state != State::Dead
    }

    pub fn facing(&self) -> Vec2 {
        Vec2::from_angle(self.heading)
    }

    /// Changes the state, counting from 0, and says so where it matters.
    pub fn begin(&mut self, state: State, events: &mut Vec<Event>) {
        if self.state == state {
            return;
        }
        self.state = state;
        self.timer = 0;
        self.until = 0;
        self.sniffing = false;
        let animal = self.id;
        match state {
            State::Alert => events.push(Event::Alerted { animal }),
            State::Flee => events.push(Event::Fled { animal }),
            State::Investigate => events.push(Event::Investigated { animal }),
            State::SquareUp => {
                self.shown = 0;
                events.push(Event::SquaredUp { animal });
            }
            State::Charge => events.push(Event::Charged { animal }),
            _ => {}
        }
        if state != State::Graze {
            self.head_down = false;
            self.goal = None;
        }
    }

    /// The encounter begins, if it has not: the animal has noticed the hunter.
    pub fn meet(&mut self, hunter: &Hunter) {
        if !self.encounter {
            self.encounter = true;
            self.hurts_at = hunter.hurts;
        }
    }

    /// Notes why it is about to change state, from what it senses.
    pub fn because(&mut self, why: Why, s: &Sensed) {
        self.notice = Notice {
            why,
            yards: s.distance,
            kind: if why == Why::Noise {
                s.noise_kind
            } else {
                None
            },
            by: if why == Why::Noise { s.noise_by } else { None },
            full: s.full,
        };
    }

    /// Turns toward an angle at most `rate` radians this step.
    pub fn turn_to(&mut self, angle: f32, rate: f32) {
        let diff = wrap(angle - self.heading);
        let most = rate * DT;
        self.heading = wrap(self.heading + diff.clamp(-most, most));
    }

    /// Turns toward a point.
    pub fn face(&mut self, point: Vec2, rate: f32) {
        let to = point - self.pos;
        if to.length() > 0.5 {
            self.turn_to(to.angle(), rate);
        }
    }
}

/// An angle brought into −π to π.
pub fn wrap(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut angle = angle;
    if !angle.is_finite() {
        return 0.0;
    }
    while angle > PI {
        angle -= TAU;
    }
    while angle < -PI {
        angle += TAU;
    }
    angle
}

/// What an animal senses this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sensed {
    /// Yards to the hunter, and whether the hunter is alive to be seen.
    pub distance: f32,
    pub hunter: bool,
    pub hunter_pos: Vec2,
    /// The rings as they are now: its head down shrinks them.
    pub aware: bool,
    pub react: bool,
    pub attack: bool,
    /// The loudest noise heard: its strength, where it was, and whether the
    /// hunter made it.
    pub noise: f32,
    pub noise_pos: Vec2,
    pub noise_by_hunter: bool,
    pub noise_kind: Option<NoiseKind>,
    /// The animal that made it, if one did.
    pub noise_by: Option<u32>,
    /// Whether its rings are at their full size: its head is up.
    pub full: bool,
    /// Its awareness by scent, and where it takes the scent to come from.
    pub scent: f32,
    pub scent_from: Vec2,
}

/// The three channels, distance, noise and scent, for one animal. Its scent
/// is its `nose` as this step's breath left it (`step`).
pub fn sense(animal: &Animal, row: &SpeciesTuning, ctx: &Ctx) -> Sensed {
    let hunter = &*ctx.hunter;
    let hunter_pos = hunter.pos();
    let distance = animal.pos.distance(hunter_pos) / yd(1.0);
    let scale = if animal.state == State::Graze && animal.head_down {
        row.head_down_rings
    } else {
        1.0
    };
    let seen = !hunter.dead;
    let mut sensed = Sensed {
        distance,
        hunter: seen,
        hunter_pos,
        aware: seen && distance <= row.aware * scale,
        react: seen && distance <= row.react * scale,
        attack: seen && distance <= row.attack * scale,
        noise: 0.0,
        noise_pos: animal.pos,
        noise_by_hunter: false,
        noise_kind: None,
        noise_by: None,
        full: scale >= 1.0,
        scent: animal.nose,
        scent_from: crate::scent::source(
            animal.pos,
            hunter_pos,
            ctx.wind,
            ctx.wind_tuning,
            ctx.scent,
        ),
    };
    let by_water = terrain::near_water(ctx.map, animal.pos, ctx.terrain.near_water);
    for heard in &ctx.noises.list {
        if heard.by_animal == Some(animal.id) {
            continue;
        }
        // An animal in flight does not run from its own herd's running.
        if animal.state == State::Flee && heard.kind == NoiseKind::Stampede {
            continue;
        }
        let hearing = if heard.kind == NoiseKind::Splash && by_water {
            row.splash
        } else {
            row.hearing
        };
        let strength = noise::heard(heard, animal.pos, hearing);
        if strength > sensed.noise {
            sensed.noise = strength;
            sensed.noise_pos = heard.pos;
            sensed.noise_by_hunter = heard.by_hunter;
            sensed.noise_kind = Some(heard.kind);
            sensed.noise_by = heard.by_animal;
        }
    }
    sensed
}

/// What the species' steps share and change besides the animal.
pub struct Ctx<'a> {
    pub hunter: &'a mut Hunter,
    pub hunter_tuning: &'a HunterTuning,
    pub map: &'a Map,
    pub area: Rect,
    pub noises: &'a mut Noises,
    pub noise: &'a NoiseTuning,
    pub terrain: &'a TerrainTuning,
    pub wind: &'a Wind,
    pub wind_tuning: &'a WindTuning,
    pub scent: &'a ScentTuning,
    pub rng: &'a mut Rng,
    pub bursts: &'a mut Vec<Burst>,
    pub tick: u32,
}

/// Whether a land animal may stand at `point`: never in the deep water, never
/// off the map unless it is leaving, and in the woods only if `woods` allows.
pub fn passable(ctx: &Ctx, point: Vec2, woods: bool, leaving: bool) -> bool {
    if !ctx.area.contains(point) {
        return leaving;
    }
    match ctx.map.cell_at(point).and_then(|cell| ctx.map.kind(cell)) {
        Some("water") => false,
        Some("woods") => woods,
        _ => true,
    }
}

/// Moves a land animal along `dir` at `speed` yards a second, times the
/// ground's speed where it stands, turning it that way. It goes round what stops
/// it by trying a little to either side; true if it could not move at all.
pub fn go(animal: &mut Animal, dir: Vec2, speed: f32, turn: f32, ctx: &Ctx, woods: bool) -> bool {
    let speed = speed * ctx.terrain.speed_at(ctx.map, animal.pos);
    let leaving = animal.leaving;
    go_by(animal, dir, speed, turn, ctx, |ctx, point| {
        passable(ctx, point, woods, leaving)
    })
}

/// The same with the ground it may stand on given, and the speed as it is.
pub fn go_by(
    animal: &mut Animal,
    dir: Vec2,
    speed: f32,
    turn: f32,
    ctx: &Ctx,
    ok: impl Fn(&Ctx, Vec2) -> bool,
) -> bool {
    if dir.length() < 0.001 {
        return false;
    }
    // Slowed by a stagger or a limp (`impact.rs`).
    let speed = speed * animal.pace;
    let base = dir.angle();
    for tries in [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6, 2.3, -2.3] {
        let way = Vec2::from_angle(base + tries);
        let next = animal.pos + way * yd(speed) * DT;
        if ok(ctx, next) {
            animal.pos = next;
            animal.turn_to(way.angle(), turn);
            return false;
        }
    }
    true
}

/// Runs from a point, or off the map by the nearest edge while leaving.
pub fn flee_step(animal: &mut Animal, row: &SpeciesTuning, ctx: &Ctx) {
    let away = if animal.leaving {
        let from = animal.target;
        let mut way = animal.pos - from;
        // Lean toward the nearest edge, so a leaving animal leaves.
        let area = ctx.area;
        let edges = [
            (animal.pos.x - area.x, vec2(-1.0, 0.0)),
            (area.x + area.w - animal.pos.x, vec2(1.0, 0.0)),
            (animal.pos.y - area.y, vec2(0.0, -1.0)),
            (area.y + area.h - animal.pos.y, vec2(0.0, 1.0)),
        ];
        let mut best = edges[0];
        for edge in edges {
            if edge.0 < best.0 {
                best = edge;
            }
        }
        if way.length() > 0.001 {
            way = way.normalized();
        }
        way + best.1 * 1.5
    } else {
        animal.pos - animal.target
    };
    let away = if away.length() < 0.001 {
        animal.facing()
    } else {
        away
    };
    go(animal, away, row.run, row.turn * 2.0, ctx, true);
}

/// Begins a flight from a point.
pub fn flee_from(animal: &mut Animal, from: Vec2, leaving: bool, events: &mut Vec<Event>) {
    animal.target = from;
    animal.leaving = animal.leaving || leaving;
    animal.timer = 0;
    animal.begin(State::Flee, events);
}

/// A puff of dust, of mud or of blood.
pub const DUST: Emitter = Emitter {
    count: 6,
    life: 20,
    speed: 18.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::PI,
    gravity: -10.0,
    size: 2.0,
    color: Color::hex(0xa08257),
    fade: true,
};

pub const BLOOD: Emitter = Emitter {
    count: 8,
    life: 24,
    speed: 28.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 2.0,
    color: Color::hex(0xa3343a),
    fade: true,
};

/// Every animal's step, in the order they came, then the bodies that are old
/// and the animals that left.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let area = world.map_rect();
    // The rows as the time of day has them (M6).
    let rows = crate::daytime::rows(&world.tuning, crate::daytime::part(world));
    let World {
        animals,
        hunter,
        map,
        noises,
        rng,
        tuning,
        bursts,
        tick,
        wind,
        outcomes,
        ..
    } = world;
    let plume = smell::plume(hunter.pos(), wind, &tuning.wind, &tuning.scent);
    let hunter_scent = hunter.scent(&tuning.scent);
    let mut ctx = Ctx {
        hunter,
        hunter_tuning: &tuning.hunter,
        map,
        area,
        noises,
        noise: &tuning.noise,
        terrain: &tuning.terrain,
        wind,
        wind_tuning: &tuning.wind,
        scent: &tuning.scent,
        rng,
        bursts,
        tick: *tick,
    };
    let mut angry = rows.clone();
    for species in Species::ALL {
        tuning.enraged.apply(angry.of_mut(species));
    }
    let mut own;
    for animal in animals.iter_mut() {
        let row = if animal.enraged {
            angry.of(animal.species)
        } else {
            rows.of(animal.species)
        };
        // A trophy animal's row is its own (M8).
        let row = match animal.trophy {
            Some(trophy) => {
                own = row.clone();
                crate::trophies::apply(&tuning.trophies, trophy, &mut own);
                &own
            }
            None => row,
        };
        if animal.state == State::Dead {
            animal.timer += 1;
            continue;
        }
        let near = if ctx.hunter.dead {
            None
        } else {
            plume.nearness(animal.pos)
        };
        animal.nose = smell::breathe(animal.nose, row.scent, near, hunter_scent, ctx.scent);
        let sensed = sense(animal, row, &ctx);
        match animal.species {
            Species::Deer | Species::Rabbit => deer::think(animal, &sensed, row, &mut ctx, events),
            Species::Hog => hog::think(animal, &sensed, row, &mut ctx, events),
            Species::Gator | Species::Cottonmouth | Species::Turtle => {
                gator::think(animal, &sensed, row, &mut ctx, events)
            }
        }
        // A notable runs at its first alert, and off the map for good if it
        // had noticed the hunter (M8).
        if row.wary
            && matches!(
                animal.state,
                State::Alert | State::Investigate | State::SquareUp
            )
        {
            let (from, leaving) = (animal.target, animal.encounter);
            flee_from(animal, from, leaving, events);
        }
        run_noise(animal, row, &mut ctx);
    }
    let body_time = steps(tuning.species.body_time);
    animals.retain(|animal| {
        if animal.state == State::Dead {
            return animal.timer < body_time;
        }
        if !area.contains(animal.pos) {
            events.push(Event::Left { animal: animal.id });
            if let Some(trophy) = animal.trophy {
                outcomes.push(Outcome::Spooked(trophy));
            }
            return false;
        }
        true
    });
}

/// The noise of an animal at a run, once every `stampede_every`: in flight,
/// charging, or hurrying to a noise. On water it is a splash.
fn run_noise(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx) {
    let running = match animal.state {
        State::Flee | State::Charge => true,
        State::Investigate => animal.hurried,
        _ => false,
    };
    if !running || row.stampede <= 0.0 {
        animal.stampede_in = 0;
        return;
    }
    if animal.stampede_in > 0 {
        animal.stampede_in -= 1;
        return;
    }
    let (loudness, kind) = terrain::noise_at(
        ctx.map,
        ctx.terrain,
        animal.pos,
        row.stampede,
        NoiseKind::Stampede,
    );
    ctx.noises.animal(animal.id, animal.pos, loudness, kind);
    animal.stampede_in = steps(row.stampede_every);
}

/// Harm to the animal at `index`, from the hunter's `weapon`: its encounter, its
/// death and what it earns, or how it answers.
pub fn harm(world: &mut World, index: usize, damage: f32, weapon: Weapon, events: &mut Vec<Event>) {
    let hunter_pos = world.hunter.pos();
    let hurts = world.hunter.hurts;
    let tick = world.tick;
    let row = world.row_of(&world.animals[index]);
    let animal = &mut world.animals[index];
    if !animal.alive() {
        return;
    }
    // What part of the blow its armor or its open flank made, as the journal
    // sees it; a blow on an animal that never knew lands whole.
    animal.struck = if animal.state.unaware() {
        1.0
    } else {
        armor(animal, &row, hunter_pos)
    };
    animal.notice.why = Why::Harm;
    if !animal.encounter {
        animal.encounter = true;
        animal.hurts_at = hurts;
    }
    animal.loudest = Some(Weapon::louder(animal.loudest, weapon));
    events.push(Event::Hit {
        animal: animal.id,
        damage,
    });
    world
        .bursts
        .push(Burst::new(BLOOD, animal.pos, tick, animal.id));
    crate::impact::struck(world, index, damage, weapon, row.hp);
    let animal = &mut world.animals[index];
    animal.hp -= damage;
    if animal.hp <= 0.0 {
        die(world, index, weapon, events);
        return;
    }
    match animal.species {
        Species::Deer | Species::Rabbit => {
            flee_from(animal, hunter_pos, false, events);
        }
        Species::Hog => {
            let (id, pos) = (animal.id, animal.pos);
            if matches!(
                animal.state,
                State::Graze | State::Alert | State::Investigate | State::Flee
            ) {
                animal.target = hunter_pos;
                animal.begin(State::SquareUp, events);
            }
            world.noises.animal(id, pos, row.squeal, NoiseKind::Squeal);
        }
        Species::Gator | Species::Cottonmouth | Species::Turtle => {
            // It holds its ground and turns on what hurt it.
            if matches!(animal.state, State::Graze | State::Alert) {
                animal.target = hunter_pos;
                animal.still = 0;
                animal.begin(State::Alert, events);
            }
        }
    }
}

/// The animal at `index` is dead: its kill, worth the reputation of the
/// loudest weapon of its encounter, and its trophy and tag.
fn die(world: &mut World, index: usize, weapon: Weapon, events: &mut Vec<Event>) {
    let hurts = world.hunter.hurts;
    let row = world.row_of(&world.animals[index]);
    let daytime_rep = crate::daytime::rep(world);
    let clean_bonus = world.tuning.weapons.clean_bonus;
    let species = world.animals[index].species;
    let tagged = crate::tags::tagged(&world.bank, &world.tuning.species, species);
    let animal = &mut world.animals[index];
    animal.hp = 0.0;
    animal.state = State::Dead;
    animal.timer = 0;
    animal.bleed = 0.0;
    animal.bled = 0.0;
    let loudest = animal.loudest.unwrap_or(weapon);
    let clean = hurts == animal.hurts_at;
    let mut rep = row.rep as f32 * world.tuning.weapons.multiplier(loudest);
    if clean {
        rep *= clean_bonus;
    }
    // The part of the day: a kill at night earns more (design,
    // "Progression").
    rep *= daytime_rep;
    let rep = rep.round() as u32;
    let id = animal.id;
    let trophy = animal.trophy;
    animal.under = 0;
    animal.rise = None;
    animal.kill = Some(Kill {
        rep,
        weapon: loudest,
        clean,
        poached: !tagged,
    });
    events.push(Event::Killed {
        animal: id,
        species,
        rep,
        weapon: loudest,
        clean,
    });
    if let Some(trophy) = trophy {
        world.outcomes.push(Outcome::Felled(trophy));
    }
    if !tagged {
        crate::tags::poached(world, id, species, events);
    }
}

/// A wound bleeding the animal at `index` of `amount` hit points: no blow, no
/// reaction, and its death counted as the blow's that opened it.
pub fn bleed(world: &mut World, index: usize, amount: f32, events: &mut Vec<Event>) {
    let animal = &mut world.animals[index];
    if !animal.alive() || amount <= 0.0 {
        return;
    }
    animal.hp -= amount;
    if animal.hp <= 0.0 {
        let weapon = animal.loudest.unwrap_or(Weapon::Rifle);
        die(world, index, weapon, events);
    }
}

/// The part of a blow that lands: an armored front takes less, and a flank
/// open while the animal recovers takes `flank` times as much.
pub fn armor(animal: &Animal, row: &SpeciesTuning, from: Vec2) -> f32 {
    let to = from - animal.pos;
    if to.length() < 0.001 {
        return 1.0;
    }
    let front = to.normalized().dot(animal.facing());
    if front > std::f32::consts::FRAC_1_SQRT_2 {
        row.armor_front
    } else if animal.state == State::Recover && front.abs() <= std::f32::consts::FRAC_1_SQRT_2 {
        row.flank
    } else {
        1.0
    }
}

/// The frame of an animal's sprite.
fn frame(animal: &Animal) -> u32 {
    match animal.species {
        Species::Deer => match animal.state {
            State::Dead => 3,
            State::Flee => 2,
            State::Graze if animal.head_down => 0,
            _ => 1,
        },
        Species::Hog => match animal.state {
            State::Dead => 2,
            State::SquareUp | State::Charge => 1,
            _ => 0,
        },
        Species::Gator | Species::Cottonmouth | Species::Turtle => gator::frame(animal),
        Species::Rabbit => match animal.state {
            State::Dead => 3,
            State::Flee => 2,
            State::Graze if animal.head_down => 0,
            _ => 1,
        },
    }
}

/// The sprite an animal is drawn with: its species', or a trophy's own (M8).
fn sprite(animal: &Animal) -> &'static str {
    animal
        .trophy
        .map_or(animal.species.name(), |trophy| trophy.sprite())
}

pub fn draw_shadows(world: &World, d: &mut DrawList) {
    for animal in &world.animals {
        // An ambusher under the water casts none.
        if animal.species.ambusher() && animal.head_down || animal.under > 0 {
            continue;
        }
        // One hidden in cover casts none to give it away.
        if !crate::cover::seen(world, animal) {
            continue;
        }
        d.sprite(sprite(animal), animal.pos + vec2(2.0, 3.0))
            .frame(frame(animal))
            .rotate(animal.heading)
            .blend(Blend::Darker)
            .tag("shadow", animal.id);
    }
}

pub fn draw(world: &World, d: &mut DrawList) {
    for animal in &world.animals {
        if animal.state == State::Dead {
            d.circle(animal.pos + vec2(1.0, 2.0), 7.0, Color::hex(0x5e1f2e))
                .tag("blood", animal.id);
        }
    }
    for animal in &world.animals {
        // Old Deacon gone under shows only his bubbles (M8).
        if animal.under > 0 {
            continue;
        }
        // Deep in cover it shows in specks through the leaves, or not at all.
        let hidden = crate::cover::hidden(world, animal);
        if hidden >= 1.0 {
            continue;
        }
        let mut pos = animal.pos + crate::impact::bob(animal, world.tick);
        // A hog squaring up rocks as it paws.
        if animal.state == State::SquareUp && (animal.timer / 4) % 2 == 1 {
            pos -= animal.facing();
        }
        // A layer for the flash of a hit, or the specks of cover.
        let flash = animal.flash > 0;
        if hidden > 0.0 || flash {
            d.layer();
        }
        // A stagger trembles it a pixel side to side.
        pos += crate::impact::tremble(animal, world.tick);
        d.sprite(sprite(animal), pos)
            .frame(frame(animal))
            .rotate(animal.heading)
            .tag(animal.species.name(), animal.id);
        if animal.enraged {
            // Scarred and muddy: a shade darker all over, and a scar.
            d.sprite(sprite(animal), pos)
                .frame(frame(animal))
                .rotate(animal.heading)
                .blend(Blend::Darker)
                .tag("enraged", animal.id);
            let face = animal.facing();
            let side = face.perpendicular();
            let mid = pos - face * 2.0;
            d.line(
                mid - side * 3.0 - face * 2.0,
                mid + side * 3.0 + face * 2.0,
                Color::hex(0xd4594a),
            )
            .tag("scar", animal.id);
        }
        match (hidden > 0.0, flash) {
            (true, true) => d
                .end_layer()
                .grade(&[('*', 'w')])
                .dissolve(hidden, COVER_SEED ^ animal.id)
                .tag("hidden", animal.id),
            (true, false) => d
                .end_layer()
                .dissolve(hidden, COVER_SEED ^ animal.id)
                .tag("hidden", animal.id),
            (false, true) => d.end_layer().grade(&[('*', 'w')]).tag("flash", animal.id),
            (false, false) => {}
        }
    }
}

/// The world's noise a hidden animal's specks are picked by.
const COVER_SEED: u32 = 0xc0fe;

/// The marks over an animal: `!` on alert, `?` while it looks, a red `!` as a
/// hog squares up, and stars while it is open after a charge.
pub fn draw_marks(world: &World, d: &mut DrawList) {
    let cream = Color::hex(0xf2efe0);
    for animal in &world.animals {
        if animal.under > 0 || !crate::cover::seen(world, animal) {
            continue;
        }
        let at = animal.pos + vec2(-4.0, -24.0);
        let (text, color) = match animal.state {
            State::Alert | State::Investigate if animal.sniffing => ("~", cream),
            State::Alert => ("!", cream),
            State::Investigate => ("?", cream),
            State::SquareUp => ("!", Color::hex(0xd4594a)),
            State::Recover if animal.stunned => ("**", Color::hex(0xe8b83f)),
            State::Recover => ("*", Color::hex(0xe8b83f)),
            _ => continue,
        };
        d.text_scaled(at + vec2(1.0, 1.0), text, 2, Color::hex(0x1a1c2c))
            .tag("mark", animal.id);
        d.text_scaled(at, text, 2, color).tag("mark", animal.id);
    }
}

/// Each animal's rings as they are now: in the debug layer always, and in the
/// window too while `show_rings` is set.
pub fn draw_rings(world: &World, d: &mut DrawList) {
    for animal in &world.animals {
        if !animal.alive() {
            continue;
        }
        let row = &world.row_of(animal);
        let scale = if animal.state == State::Graze && animal.head_down {
            row.head_down_rings
        } else {
            1.0
        };
        let rings = [
            (row.aware, Color::hex(0xf2efe0)),
            (row.react, Color::hex(0xe8b83f)),
            (row.attack, Color::hex(0xd4594a)),
        ];
        for (radius, color) in rings {
            let radius = yd(radius * scale);
            if radius < 1.0 {
                continue;
            }
            let points = noise::circle_points(animal.pos, radius);
            if world.tuning.show_rings {
                d.stroke(&points, 1.0, color.with_alpha(110))
                    .closed()
                    .tag("ring", animal.id);
            }
            d.debug()
                .stroke(&points, 1.0, color)
                .closed()
                .tag("ring", animal.id);
        }
        d.debug()
            .line(animal.pos, animal.target, Color::hex(0x9a9ba3))
            .tag("target", animal.id);
    }
}

/// What must never be true of the animals.
pub fn check(world: &World) -> Result<(), String> {
    for animal in &world.animals {
        let row = &world.row_of(animal);
        let name = animal.species.name();
        if !animal.pos.x.is_finite() || !animal.pos.y.is_finite() {
            return Err(format!("{name} {} is at no place", animal.id));
        }
        if animal.state == State::Charge && animal.shown < steps(row.telegraph) {
            return Err(format!(
                "{name} {} charges after a warning of {} steps, under its {}",
                animal.id,
                animal.shown,
                steps(row.telegraph)
            ));
        }
        if matches!(animal.species, Species::Gator | Species::Turtle) {
            let ground = crate::terrain::Ground::at(&world.map, animal.pos);
            let ashore = !ground.wet()
                && !crate::terrain::near_water(&world.map, animal.pos, row.land_reach);
            if ground == crate::terrain::Ground::Woods || ashore {
                return Err(format!(
                    "{name} {} is on {ground:?} farther than its {} yards from the water",
                    animal.id, row.land_reach
                ));
            }
        }
        if animal.alive() && animal.hp <= 0.0 {
            return Err(format!(
                "{name} {} is alive with {} hp",
                animal.id, animal.hp
            ));
        }
    }
    Ok(())
}
