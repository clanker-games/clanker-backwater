//! The hunt as a run (design, "Core loop", M3): prep, the hunt, the return.
//!
//! The game opens on prep (`prep.rs`), where the hunter picks two weapons. A
//! hunt starts at the boat launch, on the creek at the clearing's west edge. A
//! kill leaves a body, and `b` beside it takes it: the body goes into the haul,
//! with the reputation its kill earned and the cash its meat and hide will
//! fetch. Nothing is banked in the swamp. `b` at the launch heads home: the haul
//! is sold, its reputation and cash banked and its kills counted, and the game
//! saves. Dying loses the haul carried and nothing else.
//!
//! What is kept between hunts and launches is the `Bank`, and it is the save.
//! Reputation is never spent and never falls; cash buys tags (M5, `tags.rs`).
//! A hunt that killed with no tag meets the Warden at the launch, who takes
//! the bodies poached, or the whole haul once his warnings are used up.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Species, State};
use crate::daytime::Part;
use crate::journal::Journal;
use crate::noise::NoiseKind;
use crate::regions::Region;
use crate::trophies::{Mount, Notable, Trophy};
use crate::weapons::Weapon;
use crate::{Event, World, steps, yd};

/// Where the game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Picking the loadout.
    Prep,
    /// In the swamp.
    Hunt,
    /// Back at the launch, the haul sold.
    Home,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HuntTuning {
    /// The loadout of a new game, before prep changes it, and of the scenarios.
    pub loadout: [Weapon; 2],
    /// Yards from the launch at which `b` heads home.
    pub launch_reach: f32,
    /// Yards from a body's edge at which `b` takes it, and the noise of taking it.
    pub take_reach: f32,
    pub take_noise: f32,
    /// Seconds a screen waits before Enter leaves it, so a held key does not
    /// skip it.
    pub screen_wait: f32,
}

/// A body carried, and what it brings at the launch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Take {
    pub species: Species,
    pub rep: u32,
    pub cash: u32,
    /// The loudest weapon of its encounter, and whether it cost the hunter no harm.
    pub weapon: Weapon,
    pub clean: bool,
    /// Killed with no tag (M5).
    #[serde(default)]
    pub poached: bool,
    /// A notable or one of the named three (M8): banked, it goes up on the
    /// wall.
    #[serde(default)]
    pub trophy: Option<Trophy>,
}

/// What the hunter keeps between hunts and between launches of the game: the
/// save. A field added after saves are out takes `#[serde(default)]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bank {
    pub rep: u32,
    pub cash: u32,
    /// Kills sold, by species.
    pub kills: Vec<(Species, u32)>,
    /// Hunts come home from, and deaths.
    pub hunts: u32,
    pub deaths: u32,
    /// The last loadout picked, which prep offers again.
    pub loadout: [Weapon; 2],
    /// Tags bought (M5), in the species' order.
    #[serde(default)]
    pub tags: Vec<Species>,
    /// The Warden's warnings given, and hauls he took whole.
    #[serde(default)]
    pub warnings: u32,
    #[serde(default)]
    pub seizures: u32,
    /// Granddaddy's almanac, as far as the hunter has filled it in. It is
    /// never taken.
    #[serde(default)]
    pub journal: Journal,
    /// The part of the day and the launch last picked at prep (M6), which
    /// prep offers again.
    #[serde(default)]
    pub daytime: Part,
    #[serde(default)]
    pub launch: usize,
    /// The region last picked at prep (M7), which prep offers again.
    #[serde(default)]
    pub region: Region,
    /// The days out (M8): a hunt come home from or a death ends one.
    #[serde(default)]
    pub day: u32,
    /// The notables out in the regions, the named three banked, the trail
    /// cameras bought, and the bar's wall (M8, `trophies.rs`).
    #[serde(default)]
    pub notables: Vec<Notable>,
    #[serde(default)]
    pub fallen: Vec<Trophy>,
    #[serde(default)]
    pub cameras: Vec<Region>,
    #[serde(default)]
    pub wall: Vec<Mount>,
}

impl Bank {
    pub fn new(tuning: &HuntTuning) -> Bank {
        Bank {
            rep: 0,
            cash: 0,
            kills: Vec::new(),
            hunts: 0,
            deaths: 0,
            loadout: tuning.loadout,
            tags: Vec::new(),
            warnings: 0,
            seizures: 0,
            journal: Journal::default(),
            daytime: Part::default(),
            launch: 0,
            region: Region::default(),
            day: 0,
            notables: Vec::new(),
            fallen: Vec::new(),
            cameras: Vec::new(),
            wall: Vec::new(),
        }
    }

    /// Kills of a species sold, all told.
    pub fn killed(&self, species: Species) -> u32 {
        self.kills
            .iter()
            .find(|(kind, _)| *kind == species)
            .map_or(0, |(_, count)| *count)
    }
}

/// A boat launch: the landing at the end of a creek that comes in from the
/// map's edge (M6: three, picked at prep). `spawn` names its cell in the map;
/// `angle` is the way the boat's bow points, out of the creek at the landing,
/// and the way the hunter faces stepping off it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub spawn: &'static str,
    pub name: &'static str,
    pub angle: f32,
}

/// The clearing's launches, in the order prep lists them: the west creek of
/// M3 by the open meadow, the north slough by the brush where deer bed, and
/// the south bend by the mud and the pond.
pub const LAUNCHES: [Launch; 3] = [
    Launch {
        spawn: "launch",
        name: "WEST CREEK",
        angle: 0.0,
    },
    Launch {
        spawn: "launch_north",
        name: "NORTH SLOUGH",
        angle: std::f32::consts::FRAC_PI_2,
    },
    Launch {
        spawn: "launch_south",
        name: "SOUTH BEND",
        angle: -std::f32::consts::FRAC_PI_2,
    },
];

/// The landing of launch `index` of a region, from the map's spawn.
pub fn launch_point(map: &Map, region: Region, index: usize) -> Option<Vec2> {
    let launch = region.launches().get(index)?;
    map.spawns_of(launch.spawn)
        .next()
        .map(|cell| map.cell_rect(cell).center())
}

/// A point given about the landing, the boat pointing east, turned to the
/// launch in hand.
fn about_launch(world: &World, offset: Vec2) -> Vec2 {
    let angle = world
        .region
        .launches()
        .get(world.launch_index)
        .map_or(0.0, |l| l.angle);
    world.launch + turn(offset, angle)
}

/// `v` turned `angle` radians clockwise on the screen.
pub fn turn(v: Vec2, angle: f32) -> Vec2 {
    let u = Vec2::from_angle(angle);
    vec2(v.x * u.x - v.y * u.y, v.x * u.y + v.y * u.x)
}

/// The middle of the boat, in the creek beside the landing.
pub fn boat_at(world: &World) -> Vec2 {
    about_launch(world, vec2(-yd(6.0), yd(2.0)))
}

/// Where the Warden stands: on the landing, beside the post.
pub fn warden_at(world: &World) -> Vec2 {
    about_launch(world, vec2(10.0, -14.0))
}

/// What `b` would do where the hunter stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Take the body at this index.
    Body(usize),
    /// Pull the spear out of an animal, or pick it up (M7).
    Spear,
    Launch,
    /// Mud underfoot to put on (M4), unless the shotgun in hand wants loading.
    Mud,
    Nothing,
}

/// What is in reach of `b`: the nearest body, then the launch, then mud
/// underfoot. On mud a shotgun short of shells loads first.
pub fn in_reach(world: &World) -> Reach {
    let hunter = &world.hunter;
    if world.phase != Phase::Hunt || hunter.dead || hunter.rolling() || hunter.held_by.is_some() {
        return Reach::Nothing;
    }
    let pos = hunter.pos();
    let reach = yd(world.tuning.hunt.take_reach);
    let mut best: Option<(usize, f32)> = None;
    for (index, animal) in world.animals.iter().enumerate() {
        if animal.state != State::Dead || animal.kill.is_none() {
            continue;
        }
        let row = world.tuning.species.of(animal.species);
        let edge = pos.distance(animal.pos) - yd(row.radius);
        if edge <= reach && best.is_none_or(|(_, b)| edge < b) {
            best = Some((index, edge));
        }
    }
    if let Some((index, _)) = best {
        return Reach::Body(index);
    }
    if crate::spear::in_reach(world) {
        return Reach::Spear;
    }
    if pos.distance(world.launch) <= yd(world.tuning.hunt.launch_reach) {
        return Reach::Launch;
    }
    let loading = match world.arms.held {
        Weapon::Shotgun => world.arms.shells < world.tuning.weapons.shells,
        Weapon::Revolver => world.arms.rounds < world.tuning.revolver.rounds,
        _ => false,
    };
    if !loading && crate::terrain::Ground::at(&world.map, pos) == crate::terrain::Ground::Mud {
        return Reach::Mud;
    }
    Reach::Nothing
}

/// `b` on what is in reach: a body taken, or the hunt ended at the launch.
/// True if `b` was used, so it does not also load the shotgun.
pub fn interact(world: &mut World, pressed: &Input, events: &mut Vec<Event>) -> bool {
    if !pressed.b {
        return false;
    }
    match in_reach(world) {
        Reach::Body(index) => {
            take(world, index, events);
            true
        }
        Reach::Spear => {
            crate::spear::pull(world, events);
            true
        }
        Reach::Launch => {
            go_home(world, events);
            true
        }
        Reach::Mud => {
            mud_up(world, events);
            true
        }
        Reach::Nothing => false,
    }
}

/// Mud from the bank smeared on: the hunter's scent cut for `mud_time`, and
/// the small noise of it.
fn mud_up(world: &mut World, events: &mut Vec<Event>) {
    let tuning = &world.tuning.scent;
    world.hunter.mud = steps(tuning.mud_time);
    let pos = world.hunter.pos();
    world.noises.hunter(pos, tuning.mud_noise, NoiseKind::Step);
    world.bursts.push(Burst::new(MUD, pos, world.tick, 7));
    events.push(Event::MuddedUp);
}

/// A splatter of mud.
const MUD: Emitter = Emitter {
    count: 10,
    life: 24,
    speed: 20.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 2.0,
    color: Color::hex(0x5e4a3c),
    fade: true,
};

/// A body into the haul, out of the world.
fn take(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let animal = world.animals.remove(index);
    crate::spear::taken(world, animal.id);
    let Some(kill) = animal.kill else {
        return;
    };
    let mut cash = world.tuning.species.of(animal.species).cash;
    if let Some(trophy) = animal.trophy {
        cash = crate::trophies::cash(&world.tuning.trophies, trophy, cash);
    }
    world.haul.push(Take {
        species: animal.species,
        rep: kill.rep,
        cash,
        weapon: kill.weapon,
        clean: kill.clean,
        poached: kill.poached,
        trophy: animal.trophy,
    });
    let pos = world.hunter.pos();
    world
        .noises
        .hunter(pos, world.tuning.hunt.take_noise, NoiseKind::Step);
    events.push(Event::Took {
        animal: animal.id,
        species: animal.species,
        rep: kill.rep,
        cash,
    });
}

/// Home at the launch: the Warden's word if the hunt poached, the haul he
/// leaves sold and banked, its kills counted, the hunt over, and a save.
pub fn go_home(world: &mut World, events: &mut Vec<Event>) {
    let carried = std::mem::take(&mut world.haul);
    let poached = world.poached.len() as u32;
    let (haul, seized, verdict) =
        crate::tags::judge(&mut world.bank, &world.tuning.warden, carried, poached);
    if let Some(verdict) = &verdict {
        events.push(Event::Warden {
            warned: matches!(verdict, crate::tags::Verdict::Warned { .. }),
            poached,
            seized: seized.len() as u32,
        });
    }
    world.seized = seized;
    world.verdict = verdict;
    let rep: u32 = haul.iter().map(|take| take.rep).sum();
    let cash: u32 = haul.iter().map(|take| take.cash).sum();
    let bank = &mut world.bank;
    bank.rep += rep;
    bank.cash += cash;
    bank.hunts += 1;
    for take in &haul {
        match bank
            .kills
            .iter_mut()
            .find(|(kind, _)| *kind == take.species)
        {
            Some((_, count)) => *count += 1,
            None => bank.kills.push((take.species, 1)),
        }
    }
    bank.kills.sort_by_key(|(kind, _)| *kind);
    events.push(Event::Returned {
        taken: haul.len() as u32,
        rep,
        cash,
    });
    crate::trophies::end_day(world, &haul, events);
    world.ledger = haul;
    world.phase = Phase::Home;
    world.phase_at = world.tick;
}

/// A death: the haul carried is lost, and the death counted, once.
pub fn died(world: &mut World, events: &mut Vec<Event>) {
    if world.mourned {
        return;
    }
    world.mourned = true;
    let lost = std::mem::take(&mut world.haul);
    world.bank.deaths += 1;
    crate::trophies::end_day(world, &[], events);
    world.lost = lost.len() as u32;
    if !lost.is_empty() {
        events.push(Event::HaulLost {
            taken: lost.len() as u32,
            rep: lost.iter().map(|take| take.rep).sum(),
            cash: lost.iter().map(|take| take.cash).sum(),
        });
    }
}

/// Whether a screen has been up long enough for Enter to leave it.
pub fn screen_done(world: &World) -> bool {
    world.tick.saturating_sub(world.phase_at) > steps(world.tuning.hunt.screen_wait)
}

/// The boat at the launch: a jon boat tied up in the creek, and the landing's post.
pub fn draw_launch(world: &World, d: &mut DrawList) {
    let angle = world
        .region
        .launches()
        .get(world.launch_index)
        .map_or(0.0, |l| l.angle);
    let at = boat_at(world);
    let p = |v: Vec2| at + turn(v, angle);
    let hull = [
        p(vec2(-18.0, -6.0)),
        p(vec2(14.0, -6.0)),
        p(vec2(20.0, -2.0)),
        p(vec2(20.0, 2.0)),
        p(vec2(14.0, 6.0)),
        p(vec2(-18.0, 6.0)),
    ];
    let shadow: Vec<Vec2> = hull.iter().map(|p| *p + vec2(2.0, 2.0)).collect();
    d.polygon(&shadow, Color::BLACK.with_alpha(90))
        .tag("boat", 0);
    d.polygon(&hull, Color::hex(0x6b6e78)).tag("boat", 0);
    let inside = [
        p(vec2(-16.0, -4.0)),
        p(vec2(13.0, -4.0)),
        p(vec2(17.0, -1.0)),
        p(vec2(17.0, 1.0)),
        p(vec2(13.0, 4.0)),
        p(vec2(-16.0, 4.0)),
    ];
    d.polygon(&inside, Color::hex(0x45475a)).tag("boat", 0);
    // The seats across it.
    for x in [-8.0, 4.0] {
        let seat = [
            p(vec2(x, -4.0)),
            p(vec2(x + 3.0, -4.0)),
            p(vec2(x + 3.0, 4.0)),
            p(vec2(x, 4.0)),
        ];
        d.polygon(&seat, Color::hex(0x6b4a33)).tag("boat", 0);
    }
    // The motor at the stern, and the rope to the landing's post.
    let motor = [
        p(vec2(-22.0, -3.0)),
        p(vec2(-17.0, -3.0)),
        p(vec2(-17.0, 3.0)),
        p(vec2(-22.0, 3.0)),
    ];
    d.polygon(&motor, Color::hex(0x1a1c2c)).tag("boat", 0);
    let post = about_launch(world, vec2(-6.0, -6.0));
    d.line(p(vec2(18.0, 0.0)), post, Color::hex(0xc8b88a))
        .tag("boat", 0);
    d.circle(post, 2.5, Color::hex(0x6b4a33)).tag("boat", 0);
}

/// What must never be true of the run.
pub fn check(world: &World) -> Result<(), String> {
    let [first, second] = world.bank.loadout;
    if first == second || first.rank() < second.rank() {
        return Err(format!(
            "the loadout is {first:?} and {second:?}, not two weapons loudest first"
        ));
    }
    if !world.arms.loadout.contains(&world.arms.held) {
        return Err(format!(
            "the hunter holds the {:?}, which is not in the loadout {:?}",
            world.arms.held, world.arms.loadout
        ));
    }
    if world.phase != Phase::Hunt && !world.haul.is_empty() {
        return Err(format!(
            "a haul of {} is carried outside a hunt, in {:?}",
            world.haul.len(),
            world.phase
        ));
    }
    if world.hunter.dead && !world.haul.is_empty() {
        return Err(format!(
            "the dead hunter still carries a haul of {}",
            world.haul.len()
        ));
    }
    if world.prep.picks.len() > 2 {
        return Err(format!("prep holds {} picks", world.prep.picks.len()));
    }
    for animal in &world.animals {
        if animal.alive() && animal.kill.is_some() {
            return Err(format!(
                "{} {} is alive with a kill on it",
                animal.species.name(),
                animal.id
            ));
        }
    }
    Ok(())
}
