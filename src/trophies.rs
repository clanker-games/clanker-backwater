//! Trophies (design, "Progression" and "Conditions", M8): the notables, the
//! named three, the trail cameras and the bar's wall.
//!
//! A day is one trip out: it ends when the hunter comes home or dies
//! (`end_day`). As each new day begins, each region without a notable may get
//! one (`chance`), a buck or a boar, at one of the region's landmarks, for two
//! to four days (`days`). A new game's first day has none. A notable is the
//! species' animal under the `notable` variant: warier, not stronger, and
//! worth more. It is `wary`: at its first alert it runs, and if it had noticed
//! the hunter it runs off the map. One that leaves is spooked and gone from
//! the region for good; `moves` lets it move to another landmark that many
//! times first (the design's open question; 0 is the design's lean). One
//! killed is gone too, and its photo goes on the wall if its body is banked.
//!
//! The named three are out every hunt in their region, each an enraged animal
//! under the `named` variant with one twist on its species' move, until the
//! body is banked: Ol' Tusker, a hog of Cypress Bayou, feints the start of his
//! first charge (`hog.rs`); Old Deacon, a gator of Blackwater, goes under and
//! comes up elsewhere, and drags the hunter toward the deep water in his roll
//! (`gator.rs`); the Widow, a cottonmouth of Blackwater, has her brood of
//! ordinary snakes round her. A trophy animal is one of the hunt's own animals
//! of its species, moved to its place, so the counts the part of the day has
//! out stay as they are.
//!
//! Trail cameras are bought once a region at prep (`a`). The camera's photos
//! show what is out there today at the part picked, and roughly where, by
//! landmark and never by a pin. The bar's wall (`b`) holds a photo of each
//! notable and named kill banked, with a small mark of the weapon it was taken
//! with, under a row kept for the named three.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Species, SpeciesTuning, State};
use crate::daytime::{Part, Variant};
use crate::hud::{CREAM, GREY, INK, RED, YELLOW, say, say_small};
use crate::hunt::{Bank, Phase, Take};
use crate::regions::Region;
use crate::terrain::Ground;
use crate::weapons::Weapon;
use crate::{Event, World, steps, yd};

/// A trophy animal: a notable of its species, or one of the named three.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trophy {
    /// The notable deer, with its rack, and the notable hog, with its tusks.
    Buck,
    Boar,
    /// The named three.
    Tusker,
    Deacon,
    Widow,
}

impl Trophy {
    pub const NAMED: [Trophy; 3] = [Trophy::Tusker, Trophy::Deacon, Trophy::Widow];

    pub fn species(self) -> Species {
        match self {
            Trophy::Buck => Species::Deer,
            Trophy::Boar | Trophy::Tusker => Species::Hog,
            Trophy::Deacon => Species::Gator,
            Trophy::Widow => Species::Cottonmouth,
        }
    }

    pub fn named(self) -> bool {
        Trophy::NAMED.contains(&self)
    }

    pub fn name(self) -> &'static str {
        match self {
            Trophy::Buck => "BIG BUCK",
            Trophy::Boar => "BIG BOAR",
            Trophy::Tusker => "OL' TUSKER",
            Trophy::Deacon => "OLD DEACON",
            Trophy::Widow => "THE WIDOW",
        }
    }

    /// The sprite it is drawn with: the oversized buck and boar for the
    /// notables and Tusker, the species' own for the other two.
    pub fn sprite(self) -> &'static str {
        match self {
            Trophy::Buck => "buck",
            Trophy::Boar | Trophy::Tusker => "boar",
            Trophy::Deacon => "gator",
            Trophy::Widow => "cottonmouth",
        }
    }

    /// The notable of a species, if it has one.
    pub fn notable_of(species: Species) -> Option<Trophy> {
        match species {
            Species::Deer => Some(Trophy::Buck),
            Species::Hog => Some(Trophy::Boar),
            _ => None,
        }
    }

    /// A named one's region and the landmark it lives by.
    pub fn haunt(self) -> Option<(Region, usize)> {
        match self {
            Trophy::Tusker => Some((Region::Bayou, 1)),
            Trophy::Deacon => Some((Region::Blackwater, 2)),
            Trophy::Widow => Some((Region::Blackwater, 0)),
            _ => None,
        }
    }
}

/// A named place on a region's map, by its cell: what a trail camera's photo
/// says, and where a notable is put.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landmark {
    pub name: &'static str,
    pub cell: (u32, u32),
}

const fn mark(name: &'static str, col: u32, row: u32) -> Landmark {
    Landmark {
        name,
        cell: (col, row),
    }
}

const SHALLOWS: [Landmark; 8] = [
    mark("WEST MEADOW", 12, 12),
    mark("NORTH BRUSH", 50, 6),
    mark("ISLAND WOODS", 15, 26),
    mark("THE POND", 47, 27),
    mark("THE DOCK", 38, 24),
    mark("MUD FLAT", 36, 30),
    mark("EAST MEADOW", 48, 14),
    mark("THE TRAIL", 37, 10),
];

const BAYOU: [Landmark; 8] = [
    mark("BOARDWALK", 21, 19),
    mark("EAST HUMMOCK", 49, 17),
    mark("WEST HUMMOCK", 10, 17),
    mark("MIDDLE HUMMOCK", 30, 18),
    mark("SOUTH FLATS", 34, 31),
    mark("SOUTH POOL", 22, 26),
    mark("EAST POOL", 45, 27),
    mark("NORTH CHANNEL", 20, 9),
];

const BLACKWATER: [Landmark; 8] = [
    mark("NORTH POOL", 24, 13),
    mark("EAST POOL", 50, 13),
    mark("SOUTH POOL", 40, 30),
    mark("WEST GLADE", 13, 20),
    mark("BRUSH GLADE", 29, 21),
    mark("EAST GLADE", 45, 21),
    mark("THE HOLLER", 40, 8),
    mark("SOUTH FLATS", 26, 28),
];

/// A region's landmarks.
pub fn landmarks(region: Region) -> &'static [Landmark] {
    match region {
        Region::Shallows => &SHALLOWS,
        Region::Bayou => &BAYOU,
        Region::Blackwater => &BLACKWATER,
    }
}

/// The middle of a landmark's cell in a map.
pub fn landmark_point(map: &Map, region: Region, index: usize) -> Vec2 {
    let marks = landmarks(region);
    let (col, row) = marks[index.min(marks.len() - 1)].cell;
    map.cell_rect(Cell::new(col, row)).center()
}

/// The landmark nearest a point.
pub fn nearest_landmark(map: &Map, region: Region, at: Vec2) -> usize {
    let mut best = (0, f32::MAX);
    for i in 0..landmarks(region).len() {
        let far = landmark_point(map, region, i).distance(at);
        if far < best.1 {
            best = (i, far);
        }
    }
    best.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrophiesTuning {
    /// The chance a day that a region without a notable gets one, and the
    /// days it stays, least and most.
    pub chance: f32,
    pub days: [u32; 2],
    /// The species a notable may be: `deer` (the buck) and `hog` (the boar).
    pub species: Vec<Species>,
    /// Times a spooked notable moves to another landmark of its region before
    /// a spooking sends it off for good.
    pub moves: u32,
    /// Yards about its landmark that a trophy animal is put.
    pub spread: f32,
    /// Dollars a trail camera costs, a region each, in the regions' order.
    pub cameras: [u32; 3],
    /// A notable's row, against its species'.
    pub notable: Variant,
    /// A named one's row, against its species' enraged one.
    pub named: Variant,
    pub tusker: TuskerTuning,
    pub deacon: DeaconTuning,
    pub widow: WidowTuning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TuskerTuning {
    /// Yards his first charge runs before he pulls up and squares up again,
    /// at most half the way to the hunter.
    pub feint: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeaconTuning {
    /// Seconds under the water, and seconds after he comes up before he may
    /// go under again.
    pub dive: f32,
    pub dive_every: f32,
    /// Yards a second his roll drags the hunter toward the deep water.
    pub drag: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WidowTuning {
    /// Ordinary cottonmouths round her, least and most, taken from those the
    /// part of the day has out; and the yards about her they lie.
    pub brood: [u32; 2],
    pub nest: f32,
}

/// A notable out in a region: which, by which landmark, and for how many
/// days more.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notable {
    pub region: Region,
    pub trophy: Trophy,
    pub landmark: usize,
    pub days: u32,
    /// Times it was spooked and moved.
    #[serde(default)]
    pub moved: u32,
}

/// A photo on the bar's wall: a trophy kill banked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mount {
    pub trophy: Trophy,
    pub region: Region,
    pub weapon: Weapon,
    pub clean: bool,
    pub rep: u32,
    /// The day it was taken.
    pub day: u32,
}

/// What became of a trophy animal in a hunt, for the end of the day.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// It left the map.
    Spooked(Trophy),
    /// It died.
    Felled(Trophy),
}

/// What prep shows over itself: the trail camera's photos of the region
/// picked, or the wall at a page.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    Camera,
    Wall { page: usize },
}

/// A trophy animal's row: the `named` or `notable` layer, and a named one's
/// twist.
pub fn apply(tuning: &TrophiesTuning, trophy: Trophy, row: &mut SpeciesTuning) {
    if !trophy.named() {
        tuning.notable.apply(row);
        return;
    }
    tuning.named.apply(row);
    match trophy {
        Trophy::Tusker => row.feint = tuning.tusker.feint,
        Trophy::Deacon => {
            row.dive = tuning.deacon.dive;
            row.dive_every = tuning.deacon.dive_every;
            row.drag = tuning.deacon.drag;
        }
        _ => {}
    }
}

/// The dollars a trophy's meat and hide, or its head, fetch: its species'
/// cash times its layer's.
pub fn cash(tuning: &TrophiesTuning, trophy: Trophy, base: u32) -> u32 {
    let times = if trophy.named() {
        tuning.named.cash
    } else {
        tuning.notable.cash
    };
    (base as f32 * times).round() as u32
}

/// The dollars a region's trail camera costs.
pub fn camera_cost(tuning: &TrophiesTuning, region: Region) -> u32 {
    tuning.cameras[region.index()]
}

/// Who a hunt in a region has out at a part of the day.
fn out_at(world: &World, region: Region, part: Part) -> crate::daytime::Out {
    world
        .tuning
        .regions
        .of(region)
        .out
        .as_ref()
        .map_or_else(|| world.tuning.daytime.of(part).out, |out| out.of(part))
}

/// The trophies out in a region today at a part of the day, with the
/// landmark each is by: the named first, then the notable, each only if the
/// part has one of its species out for it. A hunt there puts out these.
pub fn out_today(world: &World, region: Region, part: Part) -> Vec<(Trophy, usize)> {
    let out = out_at(world, region, part);
    let mut claimed: Vec<Species> = Vec::new();
    let mut list = Vec::new();
    let mut take = |trophy: Trophy, landmark: usize, list: &mut Vec<(Trophy, usize)>| {
        let species = trophy.species();
        let have = claimed.iter().filter(|s| **s == species).count() as u32;
        if out.of(species) > have {
            claimed.push(species);
            list.push((trophy, landmark));
        }
    };
    for named in Trophy::NAMED {
        if let Some((home, landmark)) = named.haunt()
            && home == region
            && !world.bank.fallen.contains(&named)
        {
            take(named, landmark, &mut list);
        }
    }
    for notable in world.bank.notables.iter().filter(|n| n.region == region) {
        take(notable.trophy, notable.landmark, &mut list);
    }
    list
}

/// Puts out the trophy animals of the hunt's region, as `out_today` has
/// them, each made from one of the hunt's own of its species, the nearest.
/// Its own `Rng`, from the world's seed, so the rest of the hunt draws as it
/// would without them.
pub fn put_out(world: &mut World, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x7209_4e5b_0b1e_5eed);
    let region = world.region;
    let spread = yd(world.tuning.trophies.spread);
    for (trophy, landmark) in out_today(world, region, crate::daytime::part(world)) {
        let near = landmark_point(&world.map, region, landmark);
        let Some(index) = nearest_of(world, trophy.species(), near) else {
            continue;
        };
        let ok: fn(Ground) -> bool = match trophy {
            Trophy::Deacon => |g| g == Ground::Water,
            Trophy::Widow => |g| matches!(g, Ground::Mud | Ground::Shallows),
            _ => |g| !g.wet() && g != Ground::Woods,
        };
        let at = spot(world, &mut rng, near, spread, ok);
        make(world, index, trophy, at);
        if trophy == Trophy::Widow {
            let [least, most] = world.tuning.trophies.widow.brood;
            let brood = least + rng.index((most.saturating_sub(least) + 1) as usize) as u32;
            let nest = yd(world.tuning.trophies.widow.nest);
            for _ in 0..brood {
                let Some(snake) = nearest_of(world, Species::Cottonmouth, at) else {
                    break;
                };
                let lie = spot(world, &mut rng, at, nest, ok);
                let animal = &mut world.animals[snake];
                animal.pos = lie;
                animal.home = lie;
                animal.goal = None;
                // Hers: kept apart from the next pick, though no trophy.
                animal.brood = true;
            }
        }
    }
}

/// The nearest live animal of a species that is no trophy and none of a
/// brood.
fn nearest_of(world: &World, species: Species, near: Vec2) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, animal) in world.animals.iter().enumerate() {
        if animal.species != species || !animal.alive() || animal.trophy.is_some() || animal.brood {
            continue;
        }
        let far = animal.pos.distance(near);
        if best.is_none_or(|(_, b)| far < b) {
            best = Some((i, far));
        }
    }
    best.map(|(i, _)| i)
}

/// The animal at `index` made a trophy at `at`: its row's hit points, and a
/// named one enraged.
fn make(world: &mut World, index: usize, trophy: Trophy, at: Vec2) {
    let animal = &mut world.animals[index];
    animal.trophy = Some(trophy);
    animal.enraged = animal.enraged || trophy.named();
    animal.pos = at;
    animal.home = at;
    animal.goal = None;
    let hp = world.row_of(&world.animals[index]).hp;
    world.animals[index].hp = hp;
}

/// A place about `center`, no farther than `spread`, on ground that `ok`
/// allows: tried at random, then cell by cell outward, then the center.
fn spot(world: &World, rng: &mut Rng, center: Vec2, spread: f32, ok: fn(Ground) -> bool) -> Vec2 {
    let area = world.map_rect();
    let fits = |at: Vec2| area.contains(at) && ok(Ground::at(&world.map, at));
    for _ in 0..24 {
        let angle = rng.range_f32(-std::f32::consts::PI, std::f32::consts::PI);
        let at = center + Vec2::from_angle(angle) * spread * rng.f32().sqrt();
        if fits(at) {
            return at;
        }
    }
    let (cw, _) = world.map.cell_size();
    let mut best: Option<(Vec2, f32)> = None;
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            let at = world.map.cell_rect(Cell::new(col, row)).center();
            let far = at.distance(center);
            if far <= 12.0 * cw as f32 && fits(at) && best.is_none_or(|(_, b)| far < b) {
                best = Some((at, far));
            }
        }
    }
    best.map_or(center, |(at, _)| at)
}

/// The end of a day out, at the launch or in death: the trophies banked go
/// up on the wall, a named one banked is gone for good, a notable killed or
/// spooked is gone from its region (or moves), and a new day begins.
pub fn end_day(world: &mut World, banked: &[Take], events: &mut Vec<Event>) {
    let day = world.bank.day;
    let region = world.region;
    for take in banked {
        let Some(trophy) = take.trophy else {
            continue;
        };
        world.bank.wall.push(Mount {
            trophy,
            region,
            weapon: take.weapon,
            clean: take.clean,
            rep: take.rep,
            day,
        });
        if trophy.named() && !world.bank.fallen.contains(&trophy) {
            world.bank.fallen.push(trophy);
        }
        events.push(Event::Mounted { trophy });
    }
    let moves = world.tuning.trophies.moves;
    let mut rng = Rng::new(day_seed(&world.bank) ^ 0x006d_07e5);
    for outcome in std::mem::take(&mut world.outcomes) {
        let (Outcome::Spooked(trophy) | Outcome::Felled(trophy)) = outcome;
        if trophy.named() {
            continue;
        }
        let Some(at) = world
            .bank
            .notables
            .iter()
            .position(|n| n.region == region && n.trophy == trophy)
        else {
            continue;
        };
        let notable = &mut world.bank.notables[at];
        if matches!(outcome, Outcome::Spooked(_)) && notable.moved < moves {
            let count = landmarks(region).len();
            let step = 1 + rng.index(count - 1);
            notable.landmark = (notable.landmark + step) % count;
            notable.moved += 1;
        } else {
            world.bank.notables.remove(at);
        }
    }
    new_day(&mut world.bank, &world.tuning.trophies);
}

/// A seed for a day's draws, from the bank: the same save draws the same.
fn day_seed(bank: &Bank) -> u64 {
    (u64::from(bank.day).wrapping_mul(0x9e37_79b9_7f4a_7c15))
        ^ (u64::from(bank.rep) << 24)
        ^ u64::from(bank.hunts + bank.deaths)
}

/// A new day: the count on, each notable a day older and gone at none, and a
/// roll in each region without one.
pub fn new_day(bank: &mut Bank, tuning: &TrophiesTuning) {
    bank.day += 1;
    for notable in &mut bank.notables {
        notable.days = notable.days.saturating_sub(1);
    }
    bank.notables.retain(|n| n.days > 0);
    let kinds: Vec<Trophy> = tuning
        .species
        .iter()
        .filter_map(|s| Trophy::notable_of(*s))
        .collect();
    let mut rng = Rng::new(day_seed(bank));
    for region in Region::ALL {
        // Every draw is made whether it is used or not, so one region's roll
        // does not change another's.
        let roll = rng.f32();
        let kind = rng.index(kinds.len().max(1));
        let landmark = rng.index(landmarks(region).len());
        let [least, most] = tuning.days;
        let days = least + rng.index((most.saturating_sub(least) + 1) as usize) as u32;
        if kinds.is_empty() || roll >= tuning.chance || days == 0 {
            continue;
        }
        if bank.notables.iter().any(|n| n.region == region) {
            continue;
        }
        bank.notables.push(Notable {
            region,
            trophy: kinds[kind],
            landmark,
            days,
            moved: 0,
        });
    }
}

// ---- Prep: the camera and the wall ----

/// The buttons under prep's tags: the journal, the trail camera and the wall.
pub fn journal_button() -> Rect {
    Rect::new(72.0, 304.0, 150.0, 16.0)
}

pub fn camera_button() -> Rect {
    Rect::new(245.0, 304.0, 150.0, 16.0)
}

pub fn wall_button() -> Rect {
    Rect::new(418.0, 304.0, 150.0, 16.0)
}

fn clicked(pressed: &Input, rect: Rect) -> bool {
    pressed.mouse_left
        && pressed
            .pointer
            .is_some_and(|(x, y)| rect.contains(vec2(x as f32, y as f32)))
}

/// Mounts a page of the wall shows, under the named row.
pub const PER_PAGE: usize = 4;

/// The wall's pages.
pub fn pages(bank: &Bank) -> usize {
    bank.wall
        .iter()
        .filter(|m| !m.trophy.named())
        .count()
        .div_ceil(PER_PAGE)
        .max(1)
}

/// At prep, `a` buys the trail camera of the region picked if it is not
/// owned and opens it, and `b` opens the wall; open, any of them, Enter or a
/// click closes it, and the arrows turn the wall's pages. True while it is
/// open, which holds prep still.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) -> bool {
    if world.phase != Phase::Prep || world.reading.is_some() {
        world.looking = None;
        return false;
    }
    if let Some(look) = world.looking {
        if let Look::Wall { page } = look {
            let count = pages(&world.bank);
            let mut page = page.min(count - 1);
            if pressed.left || pressed.wheel < 0 {
                page = (page + count - 1) % count;
            }
            if pressed.right || pressed.wheel > 0 {
                page = (page + 1) % count;
            }
            world.looking = Some(Look::Wall { page });
        }
        if pressed.start || pressed.a || pressed.b || pressed.digit_0 || pressed.mouse_left {
            world.looking = None;
            events.push(Event::LookClosed);
        }
        return true;
    }
    if pressed.a || clicked(pressed, camera_button()) {
        let region = world.prep.region;
        if !world.bank.cameras.contains(&region) {
            let cost = camera_cost(&world.tuning.trophies, region);
            if world.bank.cash < cost {
                return false;
            }
            world.bank.cash -= cost;
            world.bank.cameras.push(region);
            world.bank.cameras.sort_by_key(|r| r.index());
            events.push(Event::CameraBought { region, cost });
        }
        world.looking = Some(Look::Camera);
        events.push(Event::PhotosOpened { region });
        return true;
    }
    if pressed.b || clicked(pressed, wall_button()) {
        world.looking = Some(Look::Wall { page: 0 });
        events.push(Event::WallOpened);
        return true;
    }
    false
}

/// The three buttons on prep.
pub fn draw_buttons(world: &World, d: &mut DrawList) {
    let region = world.prep.region;
    let owned = world.bank.cameras.contains(&region);
    let cost = camera_cost(&world.tuning.trophies, region);
    let camera = if owned {
        ("{a}  TRAIL CAMERA".to_string(), CREAM)
    } else if world.bank.cash >= cost {
        (format!("{{a}}  BUY CAMERA ${cost}"), CREAM)
    } else {
        (format!("{{a}}  CAMERA ${cost}"), GREY)
    };
    let shown = world.bank.wall.len();
    let wall = (format!("{{b}}  THE WALL {shown}"), CREAM);
    let journal = ("0  JOURNAL".to_string(), CREAM);
    for (rect, (text, color), tag) in [
        (journal_button(), journal, "journal_button"),
        (camera_button(), camera, "camera_button"),
        (wall_button(), wall, "wall_button"),
    ] {
        d.rect(rect, Color::hex(0x2a2e3a)).tag(tag, 0);
        d.rect_outline(rect, GREY).tag(tag, 0);
        let x = rect.x + (rect.w - buttons::shown_len(&text) as f32 * 8.0) / 2.0;
        say_small(d, vec2(x, rect.y + 4.0), &text, color, tag);
    }
}

/// What a photo shows: a sprite and its frame, how many, two lines under it,
/// and whether it is a trophy's, framed in yellow.
struct Photo {
    sprite: &'static str,
    frame: u32,
    count: u32,
    title: String,
    place: String,
    trophy: bool,
}

/// A sprite's size, for drawing it twice as big on a photo: the engine turns
/// no stretched sprite, and a photo is never turned.
fn size(sprite: &str) -> (i32, i32) {
    match sprite {
        "deer" => (24, 12),
        "hog" => (20, 12),
        "gator" => (28, 10),
        "rabbit" => (12, 8),
        "cottonmouth" => (16, 8),
        "turtle" => (14, 12),
        "buck" => (32, 22),
        "boar" => (29, 20),
        _ => (0, 0),
    }
}

/// The frame a species stands in on a photo.
fn photo_frame(species: Species) -> u32 {
    match species {
        Species::Gator | Species::Cottonmouth | Species::Turtle => 1,
        _ => 0,
    }
}

/// Where the ordinary animals of a species are, roughly, in words.
fn whereabouts(world: &World, species: Species, part: Part) -> String {
    let row = crate::daytime::row(&world.tuning, part, species);
    if row.bedded {
        return "BEDDED IN BRUSH AND TREES".to_string();
    }
    let spawn = match species {
        Species::Deer => "deer",
        Species::Hog => "hog",
        Species::Gator => "gator",
        Species::Rabbit => "rabbit",
        Species::Cottonmouth => "snake",
        Species::Turtle => "turtle",
    };
    if let Some(cell) = world.map.spawns_of(spawn).next() {
        let at = world.map.cell_rect(cell).center();
        let near = nearest_landmark(&world.map, world.region, at);
        return format!("NEAR {}", landmarks(world.region)[near].name);
    }
    match species {
        Species::Cottonmouth => "ON THE MUD BANKS",
        Species::Turtle => "IN THE SHALLOWS",
        _ => "OUT IN THE OPEN",
    }
    .to_string()
}

/// The camera's photos of the region picked at the part picked.
fn photos(world: &World) -> Vec<Photo> {
    let region = world.region;
    let part = world.prep.part;
    let out = out_at(world, region, part);
    let trophies = out_today(world, region, part);
    let mut list = Vec::new();
    for (trophy, landmark) in &trophies {
        list.push(Photo {
            sprite: trophy.sprite(),
            frame: photo_frame(trophy.species()),
            count: 1,
            title: if *trophy == Trophy::Widow {
                "THE WIDOW AND BROOD".to_string()
            } else {
                trophy.name().to_string()
            },
            place: format!("BY {}", landmarks(region)[*landmark].name),
            trophy: true,
        });
    }
    for species in Species::ALL {
        let mut count = out.of(species);
        count -= trophies
            .iter()
            .filter(|(t, _)| t.species() == species)
            .count() as u32;
        if count == 0 {
            continue;
        }
        let name = species.name().to_uppercase();
        list.push(Photo {
            sprite: species.name(),
            frame: photo_frame(species),
            count,
            title: format!("{count} {name}"),
            place: whereabouts(world, species, part),
            trophy: false,
        });
    }
    list
}

/// The clock a photo is stamped with, at a part of the day.
fn stamp(part: Part) -> &'static str {
    match part {
        Part::Dawn => "05:52",
        Part::Day => "12:14",
        Part::Dusk => "19:06",
        Part::Night => "23:41",
    }
}

/// The open camera or wall, over prep.
pub fn draw(world: &World, d: &mut DrawList) {
    match world.looking {
        Some(Look::Camera) => draw_camera(world, d),
        Some(Look::Wall { page }) => draw_wall(world, page, d),
        None => {}
    }
}

fn draw_camera(world: &World, d: &mut DrawList) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    d.rect(Rect::new(0.0, 0.0, w, h), INK).tag("camera", 0);
    let part = world.prep.part;
    let title = format!("TRAIL CAMERA  {}", world.region.name());
    say(
        d,
        vec2((w - title.len() as f32 * 16.0) / 2.0, 10.0),
        &title,
        CREAM,
        "camera",
    );
    let line = format!("WHAT IS OUT TODAY AT {}", part.name());
    say_small(
        d,
        vec2((w - line.len() as f32 * 8.0) / 2.0, 32.0),
        &line,
        GREY,
        "camera",
    );
    let night = part == Part::Night;
    let grain: &[Color] = if night {
        &[
            Color::hex(0x1a1c2c),
            Color::hex(0x45475a),
            Color::hex(0x686b7a),
        ]
    } else {
        &[
            Color::hex(0x22402f),
            Color::hex(0x33593a),
            Color::hex(0x4a7840),
        ]
    };
    let tint = if night {
        Color::hex(0xb8d8b0)
    } else {
        Color::hex(0xe8e0c0)
    };
    let (pw, ph, gap) = (190.0, 70.0, 10.0);
    for (i, photo) in photos(world).iter().enumerate().take(9) {
        let (col, row) = ((i % 3) as f32, (i / 3) as f32);
        let x = (w - (3.0 * pw + 2.0 * gap)) / 2.0 + col * (pw + gap);
        let y = 48.0 + row * (ph + 32.0);
        let frame = Rect::new(x - 2.0, y - 2.0, pw + 4.0, ph + 4.0);
        let edge = if photo.trophy { YELLOW } else { GREY };
        d.rect(frame, edge).tag("photo_frame", i as u32);
        let image = Rect::new(x, y, pw, ph);
        d.noise(image, grain, 3, 31 + i as u32)
            .tag("photo", i as u32);
        let shown = photo.count.min(3);
        for k in 0..shown {
            let spread = 58.0;
            let off = (k as f32 - (shown as f32 - 1.0) / 2.0) * spread;
            let at = vec2(
                x + pw / 2.0 + off,
                y + ph / 2.0 + if k % 2 == 1 { 8.0 } else { 0.0 },
            );
            let (sw, sh) = size(photo.sprite);
            let mut sprite = d
                .sprite(photo.sprite, at)
                .frame(photo.frame)
                .stretch(sw, sh);
            if night {
                sprite = sprite.blend(Blend::Lighter);
            }
            sprite.tag("photo_animal", i as u32);
        }
        d.rect(image, tint)
            .blend(Blend::Multiply)
            .tag("photo", i as u32);
        let stamp = format!("{} D{}", stamp(part), world.bank.day);
        say_small(
            d,
            vec2(x + 4.0, y + ph - 11.0),
            &stamp,
            YELLOW,
            "photo_stamp",
        );
        let color = if photo.trophy { YELLOW } else { CREAM };
        say_small(
            d,
            vec2(x, y + ph + 5.0),
            &photo.title,
            color,
            "photo_caption",
        );
        say_small(
            d,
            vec2(x, y + ph + 16.0),
            &photo.place,
            GREY,
            "photo_caption",
        );
    }
    let hint = "{a}, {b}, {start} OR A CLICK TO CLOSE";
    say_small(
        d,
        vec2((w - buttons::shown_len(hint) as f32 * 8.0) / 2.0, 346.0),
        hint,
        GREY,
        "camera",
    );
}

/// A small mark of a weapon, drawn about `at`.
fn weapon_mark(d: &mut DrawList, at: Vec2, weapon: Weapon, color: Color) {
    let tag = "weapon_mark";
    match weapon {
        Weapon::Rifle => {
            d.line(at + vec2(-9.0, 2.0), at + vec2(9.0, 2.0), color)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 3.0, at.y - 2.0, 6.0, 2.0), color)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 9.0, at.y + 2.0, 4.0, 3.0), color)
                .tag(tag, 0);
        }
        Weapon::Shotgun => {
            d.line(at + vec2(-8.0, 0.0), at + vec2(8.0, 0.0), color)
                .tag(tag, 0);
            d.line(at + vec2(-8.0, 2.0), at + vec2(8.0, 2.0), color)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 9.0, at.y + 2.0, 4.0, 3.0), color)
                .tag(tag, 0);
        }
        Weapon::Revolver => {
            d.rect(Rect::new(at.x - 5.0, at.y - 2.0, 10.0, 3.0), color)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 5.0, at.y + 1.0, 3.0, 5.0), color)
                .tag(tag, 0);
        }
        Weapon::Knife => {
            d.polygon(
                &[
                    at + vec2(-1.0, -1.0),
                    at + vec2(8.0, 0.0),
                    at + vec2(-1.0, 2.0),
                ],
                color,
            )
            .tag(tag, 0);
            d.rect(Rect::new(at.x - 6.0, at.y - 1.0, 5.0, 3.0), color)
                .tag(tag, 0);
        }
        Weapon::Spear => {
            d.line(at + vec2(-10.0, 1.0), at + vec2(6.0, 1.0), color)
                .tag(tag, 0);
            d.polygon(
                &[
                    at + vec2(6.0, -2.0),
                    at + vec2(11.0, 1.0),
                    at + vec2(6.0, 4.0),
                ],
                color,
            )
            .tag(tag, 0);
        }
    }
}

/// One photo on the wall: sepia, in a cream mat, with its name, its region
/// and day, and the mark of the weapon; or the empty frame of one not taken.
fn draw_mount(d: &mut DrawList, rect: Rect, trophy: Trophy, mount: Option<&Mount>, id: u32) {
    d.rect(rect, Color::hex(0xf2efe0)).tag("mount", id);
    let image = Rect::new(rect.x + 4.0, rect.y + 4.0, rect.w - 8.0, rect.h - 30.0);
    let sepia = [
        Color::hex(0x5e4a3c),
        Color::hex(0x7d6449),
        Color::hex(0xa08257),
    ];
    let center = image.center();
    match mount {
        Some(mount) => {
            d.noise(image, &sepia, 4, 7 + id).tag("mount", id);
            let (sw, sh) = size(trophy.sprite());
            d.sprite(trophy.sprite(), center)
                .frame(photo_frame(trophy.species()))
                .stretch(sw, sh)
                .tag("mount_animal", id);
            d.rect(image, Color::hex(0xd8b888))
                .blend(Blend::Multiply)
                .tag("mount", id);
            weapon_mark(
                d,
                vec2(image.x + image.w - 14.0, image.y + image.h - 7.0),
                mount.weapon,
                Color::hex(0xf2efe0),
            );
        }
        None => {
            d.rect(image, Color::hex(0x2a2e3a)).tag("mount_empty", id);
            let (sw, sh) = size(trophy.sprite());
            d.sprite(trophy.sprite(), center)
                .frame(photo_frame(trophy.species()))
                .stretch(sw, sh)
                .blend(Blend::Darker)
                .tag("mount_empty", id);
        }
    }
    let name = trophy.name();
    d.text(vec2(rect.x + 4.0, rect.y + rect.h - 24.0), name, INK)
        .tag("mount_caption", id);
    let line = match (mount, trophy.haunt()) {
        (Some(mount), _) => format!("{} D{}", mount.region.short(), mount.day),
        (None, Some((region, _))) => format!("{} NOT YET", region.short()),
        (None, None) => String::new(),
    };
    d.text(
        vec2(rect.x + 4.0, rect.y + rect.h - 12.0),
        line,
        Color::hex(0x7d6449),
    )
    .tag("mount_caption", id);
}

fn draw_wall(world: &World, page: usize, d: &mut DrawList) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let boards = [
        Color::hex(0x36262a),
        Color::hex(0x5c3f2f),
        Color::hex(0x85603f),
    ];
    d.noise(Rect::new(0.0, 0.0, w, h), &boards, 24, 5)
        .tag("wall", 0);
    let title = "THE BAR'S WALL";
    say(
        d,
        vec2((w - title.len() as f32 * 16.0) / 2.0, 10.0),
        title,
        CREAM,
        "wall",
    );
    // The named three, each on its nail, taken or not.
    let (nw, nh, gap) = (150.0, 112.0, 24.0);
    for (i, trophy) in Trophy::NAMED.into_iter().enumerate() {
        let x = (w - (3.0 * nw + 2.0 * gap)) / 2.0 + i as f32 * (nw + gap);
        let mount = world.bank.wall.iter().find(|m| m.trophy == trophy);
        draw_mount(d, Rect::new(x, 36.0, nw, nh), trophy, mount, i as u32);
    }
    // The notables, a page at a time.
    let notables: Vec<&Mount> = world
        .bank
        .wall
        .iter()
        .filter(|m| !m.trophy.named())
        .collect();
    if notables.is_empty() {
        let line = "NO NOTABLE TAKEN YET. ONE TAKEN AND BANKED GOES UP HERE.";
        say_small(
            d,
            vec2((w - line.len() as f32 * 8.0) / 2.0, 220.0),
            line,
            CREAM,
            "wall",
        );
    }
    let (mw, mh, gap) = (128.0, 104.0, 16.0);
    for (k, mount) in notables
        .iter()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
    {
        let x = (w - (PER_PAGE as f32 * mw + (PER_PAGE - 1) as f32 * gap)) / 2.0
            + k as f32 * (mw + gap);
        draw_mount(
            d,
            Rect::new(x, 168.0, mw, mh),
            mount.trophy,
            Some(mount),
            10 + k as u32,
        );
    }
    let count = pages(&world.bank);
    let hint = if count > 1 {
        format!(
            "PAGE {} OF {count}   ARROWS TURN   {{b}} TO CLOSE",
            page + 1
        )
    } else {
        "{b}, {start} OR A CLICK TO CLOSE".to_string()
    };
    say_small(
        d,
        vec2((w - buttons::shown_len(&hint) as f32 * 8.0) / 2.0, 340.0),
        &hint,
        CREAM,
        "wall",
    );
}

// ---- In the hunt ----

/// Yards from the hunter inside which a notable's name shows over it.
const NAME_YARDS: f32 = 40.0;

/// The names over the named three, and over a notable once it has seen the
/// hunter, so the player knows what is in front of them: only within
/// `NAME_YARDS` of the hunter.
pub fn draw_names(world: &World, d: &mut DrawList) {
    for animal in &world.animals {
        let Some(trophy) = animal.trophy else {
            continue;
        };
        if !animal.alive()
            || animal.under > 0
            || (!trophy.named() && !animal.encounter)
            || !crate::cover::seen(world, animal)
        {
            continue;
        }
        // Only near enough to make the animal out, so a name far off does not
        // lie over the view (art pass).
        if animal.pos.distance(world.hunter.pos()) > yd(NAME_YARDS) {
            continue;
        }
        let name = trophy.name();
        let at = animal.pos + vec2(-(name.len() as f32) * 4.0, 16.0);
        d.text(at + vec2(1.0, 1.0), name, INK)
            .tag("trophy_name", animal.id);
        let color = if trophy.named() { RED } else { YELLOW };
        d.text(at, name, color).tag("trophy_name", animal.id);
    }
}

/// Bubbles where a diving gator swims, under the water, from where it went
/// down toward where it comes up.
pub fn draw_bubbles(world: &World, d: &mut DrawList) {
    for animal in &world.animals {
        let (Some(rise), true) = (animal.rise, animal.under > 0) else {
            continue;
        };
        let row = world.row_of(animal);
        let all = steps(row.dive).max(1) as f32;
        let gone = 1.0 - animal.under as f32 / all;
        let at = animal.pos + (rise - animal.pos) * gone;
        let wobble = ((world.tick / 6) % 3) as f32;
        for (k, off) in [vec2(-2.0, 0.0), vec2(2.0, -2.0), vec2(0.0, 3.0)]
            .iter()
            .enumerate()
        {
            let r = 1.0 + ((k as f32 + wobble) % 2.0);
            d.circle(at + *off, r, CREAM.with_alpha(160))
                .tag("bubbles", animal.id);
        }
    }
}

/// What must never be true of the trophies.
pub fn check(world: &World) -> Result<(), String> {
    for notable in &world.bank.notables {
        if notable.trophy.named() {
            return Err(format!("{} is kept as a notable", notable.trophy.name()));
        }
        if notable.landmark >= landmarks(notable.region).len() {
            return Err(format!(
                "a notable by landmark {} of {}",
                notable.landmark,
                notable.region.name()
            ));
        }
        if notable.days == 0 {
            return Err("a notable is kept with no days left".to_string());
        }
        let twice = world
            .bank
            .notables
            .iter()
            .filter(|n| n.region == notable.region)
            .count();
        if twice > 1 {
            return Err(format!("{} notables in {}", twice, notable.region.name()));
        }
    }
    let mut named = Vec::new();
    for animal in &world.animals {
        let Some(trophy) = animal.trophy else {
            continue;
        };
        if trophy.species() != animal.species {
            return Err(format!("a {} is {}", animal.species.name(), trophy.name()));
        }
        if trophy.named() {
            if !animal.enraged {
                return Err(format!("{} is not enraged", trophy.name()));
            }
            if named.contains(&trophy) {
                return Err(format!("{} is out twice", trophy.name()));
            }
            named.push(trophy);
        }
        if animal.under > 0 && (animal.rise.is_none() || animal.state == State::Dead) {
            return Err(format!(
                "{} is under with nowhere to come up",
                trophy.name()
            ));
        }
    }
    if world.looking.is_some() && world.phase != Phase::Prep {
        return Err("the camera or the wall is open outside prep".to_string());
    }
    if world.bank.cameras.len() > Region::ALL.len() {
        return Err(format!("{} trail cameras", world.bank.cameras.len()));
    }
    Ok(())
}
