//! The field journal (design, "Progression", M5): granddaddy's almanac, a
//! page a species. An entry is written from seeing a thing happen on screen,
//! not from a kill: the first hog seen to square up writes that it squares up
//! when crowded. A ring is written as a range of yards, from the hunter's
//! distance when the animal was seen to notice, to run or to come, and the
//! range narrows each time it is seen again. Nothing is written that was not
//! witnessed: the animal on the screen, the hunter alive. Granddaddy's own
//! notes, from `tuning.toml`, are there from the start, in his hand.
//!
//! `start` opens the journal in a hunt, and the swamp waits while it is open;
//! `0` opens it anywhere, prep and home too. The arrows, the wheel, `1` to `4`
//! or a click on a tab turn the pages; Enter, `0` or `b` close it. The journal
//! is in the bank: it is saved, a death keeps it and the Warden never takes it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Animal, Species, SpeciesTuning, State, Why};
use crate::hud::{CREAM, GREY, INK, YELLOW, say, say_small};
use crate::hunt::Phase;
use crate::noise::NoiseKind;
use crate::{Event, World, steps};

/// What can be written of an animal. The first three are its rings, written
/// as ranges; the rest are things it was seen to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Note {
    Aware,
    React,
    Attack,
    HeadDown,
    GoesForGood,
    ShotBrings,
    NoseUp,
    RunsFromScent,
    FollowsScent,
    Spooked,
    PutsUpDeer,
    SquaresUp,
    Charges,
    Open,
    Stunned,
    Armored,
    HearsSplash,
    StillAtShot,
    Gapes,
    DeathRoll,
    BreaksFree,
    Flank,
    /// The cottonmouth's bite works slow (M7).
    Venom,
}

impl Note {
    /// A ring, written as a range of yards.
    pub fn ranged(self) -> bool {
        matches!(self, Note::Aware | Note::React | Note::Attack)
    }
}

/// The pages, in the almanac's order: what teaches noise, scent, then the
/// fights, M7's ambushers last.
pub const PAGES: [Species; 6] = [
    Species::Rabbit,
    Species::Deer,
    Species::Hog,
    Species::Gator,
    Species::Cottonmouth,
    Species::Turtle,
];

/// What a species' page holds, in its order.
pub fn page(species: Species) -> &'static [Note] {
    use Note::*;
    match species {
        Species::Rabbit => &[Aware, React, HeadDown, GoesForGood, NoseUp, PutsUpDeer],
        Species::Deer => &[
            Aware,
            React,
            HeadDown,
            GoesForGood,
            NoseUp,
            RunsFromScent,
            Spooked,
        ],
        Species::Hog => &[
            Aware,
            React,
            HeadDown,
            ShotBrings,
            NoseUp,
            FollowsScent,
            SquaresUp,
            Charges,
            Open,
            Stunned,
            Armored,
        ],
        Species::Gator => &[
            Aware,
            React,
            Attack,
            HearsSplash,
            StillAtShot,
            Gapes,
            DeathRoll,
            BreaksFree,
            Flank,
        ],
        Species::Cottonmouth => &[Aware, React, Attack, StillAtShot, Gapes, Venom],
        Species::Turtle => &[
            Aware,
            React,
            Attack,
            HearsSplash,
            Gapes,
            DeathRoll,
            BreaksFree,
            Armored,
            Flank,
        ],
    }
}

/// Granddaddy's notes, a list a species, there from the first page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Granddaddy {
    pub rabbit: Vec<Note>,
    pub deer: Vec<Note>,
    pub hog: Vec<Note>,
    pub gator: Vec<Note>,
    #[serde(default)]
    pub cottonmouth: Vec<Note>,
    #[serde(default)]
    pub turtle: Vec<Note>,
}

impl Granddaddy {
    pub fn of(&self, species: Species) -> &[Note] {
        match species {
            Species::Rabbit => &self.rabbit,
            Species::Deer => &self.deer,
            Species::Hog => &self.hog,
            Species::Gator => &self.gator,
            Species::Cottonmouth => &self.cottonmouth,
            Species::Turtle => &self.turtle,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalTuning {
    /// Yards either side of what was seen that a range is written with after
    /// one sighting; after `n` it is this over `n`.
    pub margin: f32,
    /// Seconds a new entry is shown on the screen.
    pub jot_time: f32,
    pub granddaddy: Granddaddy,
}

/// One entry written: how often it was seen and, for a ring, the nearest and
/// farthest yards it was seen at.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub species: Species,
    pub note: Note,
    pub seen: u32,
    #[serde(default)]
    pub lo: f32,
    #[serde(default)]
    pub hi: f32,
}

/// What the hunter has written, in the bank.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Journal {
    /// By species, then note.
    pub entries: Vec<Entry>,
}

/// How a line of a page is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known {
    No,
    Granddaddy,
    Seen,
}

impl Journal {
    pub fn entry(&self, species: Species, note: Note) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|entry| entry.species == species && entry.note == note)
    }

    /// A sighting written down, with the yards for a ring. True if it is new.
    pub fn witness(&mut self, species: Species, note: Note, yards: Option<f32>) -> bool {
        let yards = yards.unwrap_or(0.0);
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.species == species && entry.note == note)
        {
            entry.seen += 1;
            entry.lo = entry.lo.min(yards);
            entry.hi = entry.hi.max(yards);
            return false;
        }
        self.entries.push(Entry {
            species,
            note,
            seen: 1,
            lo: yards,
            hi: yards,
        });
        self.entries
            .sort_by_key(|entry| (entry.species, entry.note));
        true
    }

    pub fn known(&self, tuning: &JournalTuning, species: Species, note: Note) -> Known {
        if self.entry(species, note).is_some() {
            Known::Seen
        } else if tuning.granddaddy.of(species).contains(&note) {
            Known::Granddaddy
        } else {
            Known::No
        }
    }

    /// Lines known of a species' page, and its lines.
    pub fn filled(&self, tuning: &JournalTuning, species: Species) -> (usize, usize) {
        let notes = page(species);
        let known = notes
            .iter()
            .filter(|note| self.known(tuning, species, **note) != Known::No)
            .count();
        (known, notes.len())
    }
}

/// The range written for a ring: whole yards, `margin` over the sightings
/// either side of the nearest and farthest seen.
pub fn range(entry: &Entry, margin: f32) -> (u32, u32) {
    let pad = margin / entry.seen.max(1) as f32;
    let lo = (entry.lo - pad).floor().max(0.0) as u32;
    let hi = (entry.hi + pad).ceil().max(0.0) as u32;
    (lo, hi)
}

/// A line of a page, in words.
pub fn words(species: Species, note: Note, row: &SpeciesTuning) -> &'static str {
    match note {
        Note::Aware => "NOTICES YOU AT",
        Note::React => match species {
            Species::Hog => "SQUARES UP AT",
            _ if species.ambusher() => "STALKS YOU AT",
            _ => "RUNS FROM YOU AT",
        },
        Note::Attack => match species {
            Species::Cottonmouth => "STRIKES AT",
            Species::Turtle => "SNAPS AT",
            _ => "LUNGES AT",
        },
        Note::HeadDown if row.head_down_rings <= 0.0 => "SEES NOTHING WITH ITS HEAD DOWN",
        Note::HeadDown => "SEES LESS WITH ITS HEAD DOWN",
        Note::GoesForGood => "A SHOT SENDS IT OFF FOR GOOD",
        Note::ShotBrings => "A SHOT BRINGS IT AT A RUN",
        Note::NoseUp => "NOSE UP INTO THE WIND AT YOUR SCENT",
        Note::RunsFromScent => "RUNS IF IT SMELLS YOU LONG",
        Note::FollowsScent => "WALKS UP THE WIND TO FIND YOU",
        Note::Spooked => "A RUNNING ANIMAL PUTS IT UP",
        Note::PutsUpDeer => "ITS BOLT CAN PUT UP A DEER",
        Note::SquaresUp => "SQUARES UP AND PAWS WHEN CROWDED",
        Note::Charges => "CHARGES IN A STRAIGHT LINE",
        Note::Open => "STANDS OPEN A MOMENT AFTER A CHARGE",
        Note::Stunned => "STUNNED IF IT CHARGES SOMETHING SOLID",
        Note::Armored => "ITS HEAD IS ARMORED",
        Note::HearsSplash => "HEARS A SPLASH FROM FAR OFF",
        Note::StillAtShot => "GOES STILL AT A GUNSHOT",
        Note::Gapes => match species {
            Species::Cottonmouth => "COILS AND GAPES WHITE FIRST",
            Species::Turtle => "OPENS ITS BEAK BEFORE IT SNAPS",
            _ => "GAPES BEFORE IT LUNGES",
        },
        Note::DeathRoll if species == Species::Turtle => "SNAPS AND HOLDS ON",
        Note::DeathRoll => "ROLLS YOU IN ITS JAWS",
        Note::BreaksFree => "A ROLL BREAKS ITS GRIP",
        Note::Flank => "ITS FLANK IS OPEN AFTER A LUNGE",
        Note::Venom => "ITS BITE KEEPS HURTING AFTER",
    }
}

/// A line as the page shows it, ranges with their yards.
pub fn line(world: &World, species: Species, note: Note) -> String {
    let row = world.tuning.species.of(species);
    let text = words(species, note, row);
    match world.bank.journal.entry(species, note) {
        Some(entry) if note.ranged() => {
            let (lo, hi) = range(entry, world.tuning.journal.margin);
            if lo == hi {
                format!("{text} {lo} YD")
            } else {
                format!("{text} {lo}-{hi} YD")
            }
        }
        _ => text.to_string(),
    }
}

/// An entry newly written, for the screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Jot {
    pub species: Species,
    pub note: Note,
    pub tick: u32,
}

/// Whether an animal can be seen: alive or just killed, in the view, and not
/// hidden deep in cover (`cover.rs`).
fn in_view(world: &World, animal: &Animal) -> bool {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    Rect::new(world.camera.x, world.camera.y, w as f32, h as f32).contains(animal.pos)
        && crate::cover::seen(world, animal)
}

/// What the step showed, written into the journal: the events of the step,
/// from `first`, and what the animals on screen are doing.
pub fn watch(world: &mut World, first: usize, events: &mut Vec<Event>) {
    if world.hunter.dead || world.phase != Phase::Hunt {
        return;
    }
    let mut seen: Vec<(Species, Note, Option<f32>)> = Vec::new();
    let shown = |world: &World, id: u32| -> Option<Animal> {
        world
            .animal(id)
            .filter(|animal| in_view(world, animal))
            .cloned()
    };
    for event in &events[first..] {
        match *event {
            Event::Alerted { animal } => {
                let Some(a) = shown(world, animal) else {
                    continue;
                };
                let n = a.notice;
                if a.sniffing {
                    seen.push((a.species, Note::NoseUp, None));
                } else if n.why == Why::Sight && n.full {
                    seen.push((a.species, Note::Aware, Some(n.yards)));
                } else if n.why == Why::Noise && n.kind == Some(NoiseKind::Splash) {
                    seen.push((a.species, Note::HearsSplash, None));
                }
            }
            Event::Fled { animal } => {
                let Some(a) = shown(world, animal) else {
                    continue;
                };
                let n = a.notice;
                match n.why {
                    Why::Sight if n.full => seen.push((a.species, Note::React, Some(n.yards))),
                    Why::Scent => seen.push((a.species, Note::RunsFromScent, None)),
                    Why::Noise if n.kind == Some(NoiseKind::Shot) && a.leaving => {
                        seen.push((a.species, Note::GoesForGood, None));
                    }
                    Why::Noise if n.kind == Some(NoiseKind::Stampede) => {
                        seen.push((a.species, Note::Spooked, None));
                        let by = n.by.and_then(|id| world.animal(id)).map(|by| by.species);
                        if by == Some(Species::Rabbit) && a.species == Species::Deer {
                            seen.push((Species::Rabbit, Note::PutsUpDeer, None));
                        }
                    }
                    _ => {}
                }
            }
            Event::Investigated { animal } => {
                let Some(a) = shown(world, animal) else {
                    continue;
                };
                let n = a.notice;
                if a.sniffing {
                    seen.push((a.species, Note::FollowsScent, None));
                } else if n.why == Why::Noise && n.kind == Some(NoiseKind::Shot) && a.hurried {
                    seen.push((a.species, Note::ShotBrings, None));
                } else if a.species.ambusher() && n.why == Why::Sight && n.full {
                    seen.push((a.species, Note::React, Some(n.yards)));
                }
            }
            Event::SquaredUp { animal } => {
                let Some(a) = shown(world, animal) else {
                    continue;
                };
                let n = a.notice;
                let (warning, ring) = if a.species.ambusher() {
                    (Note::Gapes, Note::Attack)
                } else {
                    (Note::SquaresUp, Note::React)
                };
                seen.push((a.species, warning, None));
                if n.why == Why::Sight && n.full {
                    seen.push((a.species, ring, Some(n.yards)));
                }
            }
            Event::Charged { animal } => {
                if let Some(a) = shown(world, animal) {
                    seen.push((a.species, Note::Charges, None));
                }
            }
            Event::Seized { animal } => {
                if let Some(a) = shown(world, animal) {
                    seen.push((a.species, Note::DeathRoll, None));
                }
            }
            Event::BrokeFree => {
                let species = world
                    .hunter
                    .freed_from
                    .and_then(|id| world.animal(id))
                    .map_or(Species::Gator, |a| a.species);
                seen.push((species, Note::BreaksFree, None));
            }
            Event::Envenomed { animal, .. } => {
                if let Some(a) = shown(world, animal) {
                    seen.push((a.species, Note::Venom, None));
                }
            }
            Event::Hit { animal, .. } => {
                let Some(a) = shown(world, animal) else {
                    continue;
                };
                if a.struck < 1.0 {
                    seen.push((a.species, Note::Armored, None));
                } else if a.struck > 1.0 {
                    seen.push((a.species, Note::Flank, None));
                }
            }
            _ => {}
        }
    }
    let hunter = world.hunter.pos();
    for a in &world.animals {
        if !a.alive() || !in_view(world, a) {
            continue;
        }
        let row = world.tuning.species.of(a.species);
        if a.state == State::Recover && a.timer == 0 && !a.species.ambusher() {
            let note = if a.stunned { Note::Stunned } else { Note::Open };
            seen.push((a.species, note, None));
        }
        let yards = a.pos.distance(hunter) / crate::YARD;
        if a.state == State::Graze
            && a.head_down
            && row.head_down_rings < 1.0
            && yards <= row.aware
            && !a.species.ambusher()
        {
            seen.push((a.species, Note::HeadDown, None));
        }
        if a.species.ambusher()
            && a.still == steps(row.calm)
            && a.notice.why == Why::Noise
            && a.notice.kind == Some(NoiseKind::Shot)
        {
            seen.push((a.species, Note::StillAtShot, None));
        }
    }
    for (species, note, yards) in seen {
        if !page(species).contains(&note) {
            continue;
        }
        let known = world
            .bank
            .journal
            .known(&world.tuning.journal, species, note);
        let new = world.bank.journal.witness(species, note, yards);
        if new && known == Known::No {
            world.jots.push(Jot {
                species,
                note,
                tick: world.tick,
            });
            events.push(Event::Wrote { species, note });
        }
    }
    let keep = steps(world.tuning.journal.jot_time);
    let tick = world.tick;
    world
        .jots
        .retain(|jot| tick.saturating_sub(jot.tick) < keep);
}

/// The tab of the `i`th page, in the canvas.
pub fn tab(i: usize) -> Rect {
    let (w, gap) = (96.0, 6.0);
    let x = (640.0 - (PAGES.len() as f32 * w + (PAGES.len() - 1) as f32 * gap)) / 2.0
        + i as f32 * (w + gap);
    Rect::new(x, 52.0, w, 24.0)
}

/// A page's name on its tab, short enough for it.
fn tab_name(species: Species) -> &'static str {
    match species {
        Species::Cottonmouth => "SNAKE",
        Species::Rabbit => "RABBIT",
        Species::Deer => "DEER",
        Species::Hog => "HOG",
        Species::Gator => "GATOR",
        Species::Turtle => "TURTLE",
    }
}

/// The journal's keys, while it is open or to open it. True if the step was
/// the journal's, so the rest of the game does not see it.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) -> bool {
    if let Some(page) = world.reading {
        let count = PAGES.len();
        let mut page = page;
        if pressed.left || pressed.wheel < 0 {
            page = (page + count - 1) % count;
        }
        if pressed.right || pressed.wheel > 0 {
            page = (page + 1) % count;
        }
        for i in 0..count {
            let clicked = pressed.mouse_left
                && pressed
                    .pointer
                    .is_some_and(|(x, y)| tab(i).contains(vec2(x as f32, y as f32)));
            if pressed.digit(i + 1) || clicked {
                page = i;
            }
        }
        world.reading = Some(page);
        world.page = page;
        if pressed.start || pressed.digit_0 || pressed.b {
            world.reading = None;
            events.push(Event::JournalClosed);
        }
        return true;
    }
    let by_start = pressed.start && world.phase == Phase::Hunt && !world.hunter.dead;
    // At prep, its button too (M8).
    let by_click = world.phase == Phase::Prep
        && pressed.mouse_left
        && pressed.pointer.is_some_and(|(x, y)| {
            crate::trophies::journal_button().contains(vec2(x as f32, y as f32))
        });
    if pressed.digit_0 || by_start || by_click {
        world.reading = Some(world.page);
        events.push(Event::JournalOpened {
            page: world.page as u32,
        });
        return true;
    }
    false
}

/// The open journal, over everything.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(at) = world.reading else {
        return;
    };
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let paper = Color::hex(0xf2efe0);
    let hand = Color::hex(0x7d6449);
    d.rect(Rect::new(0.0, 0.0, w, h), INK.with_alpha(220))
        .tag("journal", 0);
    let title = "GRANDDADDY'S ALMANAC";
    say(
        d,
        vec2((w - title.len() as f32 * 16.0) / 2.0, 18.0),
        title,
        CREAM,
        "journal",
    );
    let tuning = &world.tuning.journal;
    for (i, species) in PAGES.iter().enumerate() {
        let rect = tab(i);
        let open = i == at;
        let (fill, edge) = if open {
            (paper, YELLOW)
        } else {
            (Color::hex(0x2a2e3a), GREY)
        };
        d.rect(rect, fill).tag("journal_tab", i as u32);
        d.rect_outline(rect, edge).tag("journal_tab", i as u32);
        let (known, all) = world.bank.journal.filled(tuning, *species);
        let text = format!("{} {}/{}", tab_name(*species), known, all);
        let color = if open { INK } else { CREAM };
        d.text(
            vec2(
                rect.x + (rect.w - text.len() as f32 * 8.0) / 2.0,
                rect.y + 8.0,
            ),
            text,
            color,
        )
        .tag("journal_tab", i as u32);
    }
    let sheet = Rect::new(60.0, 84.0, w - 120.0, h - 128.0);
    d.rect(sheet, paper).tag("journal", 0);
    d.rect_outline(sheet, Color::hex(0xa08257))
        .tag("journal", 0);
    let species = PAGES[at];
    let mut y = sheet.y + 14.0;
    for note in page(species) {
        let x = sheet.x + 18.0;
        match world.bank.journal.known(tuning, species, *note) {
            Known::Seen => {
                let text = format!("- {}", line(world, species, *note));
                d.text(vec2(x, y), text, INK)
                    .tag("journal_line", *note as u32);
            }
            Known::Granddaddy => {
                let text = format!("- {}", line(world, species, *note));
                d.text(vec2(x, y), text, hand)
                    .tag("journal_granddaddy", *note as u32);
            }
            Known::No => {
                d.text(vec2(x, y), "- . . .", Color::hex(0x9a9ba3))
                    .tag("journal_blank", *note as u32);
            }
        }
        y += 16.0;
    }
    let hint = "ARROWS OR 1-6 TURN THE PAGE   {start} OR 0 CLOSES";
    say_small(
        d,
        vec2((w - buttons::shown_len(hint) as f32 * 8.0) / 2.0, h - 30.0),
        hint,
        CREAM,
        "journal",
    );
}

/// A new entry, for a moment at the top of the screen.
pub fn draw_jots(world: &World, d: &mut DrawList) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let mut y = h as f32 - 100.0;
    for jot in world.jots.iter().rev().take(2) {
        let row = world.tuning.species.of(jot.species);
        let text = format!(
            "JOURNAL  {}: {}",
            jot.species.name().to_uppercase(),
            words(jot.species, jot.note, row)
        );
        say_small(
            d,
            vec2((w as f32 - text.len() as f32 * 8.0) / 2.0, y),
            &text,
            CREAM,
            "jot",
        );
        y += 12.0;
    }
}

/// What must never be true of the journal.
pub fn check(world: &World) -> Result<(), String> {
    for entry in &world.bank.journal.entries {
        if entry.seen == 0 || entry.lo > entry.hi || !entry.lo.is_finite() || !entry.hi.is_finite()
        {
            return Err(format!(
                "the journal's {} {:?} is seen {} times from {} to {}",
                entry.species.name(),
                entry.note,
                entry.seen,
                entry.lo,
                entry.hi
            ));
        }
        if !page(entry.species).contains(&entry.note) {
            return Err(format!(
                "the journal has {:?} on the {} page, which has no such line",
                entry.note,
                entry.species.name()
            ));
        }
    }
    if world.reading.is_some_and(|page| page >= PAGES.len()) {
        return Err("the journal is open past its last page".to_string());
    }
    Ok(())
}
