//! Prep (design, "Core loop", M3): before a hunt the hunter picks two of the
//! weapons owned to take into the swamp. A card a weapon, clicked or picked by
//! its digit; a third pick puts back the one picked first; Enter launches the
//! boat once two are picked. The loadout goes loudest first, so `1` is the
//! louder of the two in the swamp.
//!
//! Under the cards are the tags for sale (M5, `tags.rs`): a button a species
//! whose tag is not free, clicked or bought by its digit after the weapons'
//! (`4`, `5`). A tag is bought once and kept. `0` opens the journal.
//!
//! Above them, the conditions (M6): the clearing drawn small with its boat
//! launches and the wind across it, the part of the day to set out in (the
//! left and right arrows, or a click) and the launch to set out from (up and
//! down, or a click). Each part says in a line who is out. The picks are kept
//! in the bank and offered again.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::Species;
use crate::daytime::Part;
use crate::hud::{CREAM, GREY, INK, YELLOW, say, say_small};
use crate::hunt::LAUNCHES;
use crate::tags::{self, Offer};
use crate::weapons::Weapon;
use crate::{Event, World};

/// The picks so far: the weapons in the order they were picked, the part of
/// the day and the launch.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Prep {
    pub picks: Vec<Weapon>,
    pub part: Part,
    pub launch: usize,
}

impl Prep {
    /// Prep offering a loadout, a part of the day and a launch again.
    pub fn new(loadout: [Weapon; 2], part: Part, launch: usize) -> Prep {
        Prep {
            picks: loadout.to_vec(),
            part,
            launch,
        }
    }

    /// The two picked, loudest first, when two are.
    pub fn loadout(&self) -> Option<[Weapon; 2]> {
        let [a, b] = self.picks.as_slice() else {
            return None;
        };
        Some(if a.rank() >= b.rank() {
            [*a, *b]
        } else {
            [*b, *a]
        })
    }

    /// A weapon picked, or put back if it was: a third pick puts back the first.
    pub fn toggle(&mut self, weapon: Weapon, events: &mut Vec<Event>) {
        if let Some(at) = self.picks.iter().position(|w| *w == weapon) {
            self.picks.remove(at);
            events.push(Event::PutBack { weapon });
            return;
        }
        if self.picks.len() >= 2 {
            let back = self.picks.remove(0);
            events.push(Event::PutBack { weapon: back });
        }
        self.picks.push(weapon);
        events.push(Event::Picked { weapon });
    }
}

/// The weapons the hunter owns: from the start, the rifle, the shotgun and the
/// knife (design, "Settled"). The revolver and the spear come with M7.
pub fn owned(_world: &World) -> Vec<Weapon> {
    Weapon::ALL.to_vec()
}

/// The card of the `i`th weapon owned, in the canvas.
pub fn card(i: usize) -> Rect {
    let (w, h, gap) = (184.0, 92.0, 20.0);
    let x = (640.0 - (3.0 * w + 2.0 * gap)) / 2.0 + i as f32 * (w + gap);
    Rect::new(x, 168.0, w, h)
}

/// The button of the `i`th tag for sale, of `count`, in the canvas.
pub fn tag_button(i: usize, count: usize) -> Rect {
    let (w, h, gap) = (220.0, 22.0, 20.0);
    let all = count as f32 * w + count.saturating_sub(1) as f32 * gap;
    let x = (640.0 - all) / 2.0 + i as f32 * (w + gap);
    Rect::new(x, 270.0, w, h)
}

/// The clearing drawn small: its place, and pixels a cell.
pub const CHART: (f32, f32, f32) = (52.0, 58.0, 2.0);

/// The button of the `i`th part of the day.
pub fn time_button(i: usize) -> Rect {
    Rect::new(212.0 + i as f32 * 96.0, 62.0, 88.0, 20.0)
}

/// The button of the `i`th launch.
pub fn launch_button(i: usize) -> Rect {
    Rect::new(212.0 + i as f32 * 128.0, 116.0, 120.0, 20.0)
}

/// Where a click lands among `count` buttons, if on one.
fn clicked(pressed: &Input, count: usize, button: impl Fn(usize) -> Rect) -> Option<usize> {
    if !pressed.mouse_left {
        return None;
    }
    let (x, y) = pressed.pointer?;
    (0..count).find(|i| button(*i).contains(vec2(x as f32, y as f32)))
}

/// The launches the map has, by their index in `LAUNCHES`.
pub fn launches(world: &World) -> Vec<usize> {
    (0..LAUNCHES.len())
        .filter(|i| crate::hunt::launch_point(&world.map, *i).is_some())
        .collect()
}

/// The arrows and clicks on the part of the day and the launch.
fn conditions(world: &mut World, pressed: &Input, events: &mut Vec<Event>) {
    let now = world.prep.part.index();
    let mut part = now;
    if pressed.right {
        part = (part + 1) % 4;
    }
    if pressed.left {
        part = (part + 3) % 4;
    }
    if let Some(i) = clicked(pressed, 4, time_button) {
        part = i;
    }
    if part != now {
        world.prep.part = Part::ALL[part];
        world.daytime = world.prep.part;
        events.push(Event::PickedTime {
            part: world.prep.part,
        });
    }
    let have = launches(world);
    if have.is_empty() {
        return;
    }
    let at = have
        .iter()
        .position(|i| *i == world.prep.launch)
        .unwrap_or(0);
    let mut pick = at;
    if pressed.down {
        pick = (pick + 1) % have.len();
    }
    if pressed.up {
        pick = (pick + have.len() - 1) % have.len();
    }
    if let Some(i) = clicked(pressed, have.len(), launch_button) {
        pick = i;
    }
    if have[pick] != world.prep.launch {
        world.prep.launch = have[pick];
        events.push(Event::PickedLaunch {
            launch: have[pick] as u32,
        });
    }
}

/// The digit that buys the `i`th tag for sale: after the weapons'.
pub fn tag_key(world: &World, i: usize) -> usize {
    owned(world).len() + 1 + i
}

/// One step of prep; true when Enter launches the hunt.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) -> bool {
    conditions(world, pressed, events);
    let owned = owned(world);
    for (i, weapon) in owned.iter().enumerate() {
        let by_digit = pressed.digit(i + 1);
        let by_click = pressed.mouse_left
            && pressed
                .pointer
                .is_some_and(|(x, y)| card(i).contains(vec2(x as f32, y as f32)));
        if by_digit || by_click {
            world.prep.toggle(*weapon, events);
        }
    }
    let sale = tags::for_sale(&world.tuning.species);
    for (i, species) in sale.iter().enumerate() {
        let by_digit = pressed.digit(tag_key(world, i));
        let by_click = pressed.mouse_left
            && pressed
                .pointer
                .is_some_and(|(x, y)| tag_button(i, sale.len()).contains(vec2(x as f32, y as f32)));
        if by_digit || by_click {
            tags::buy(world, *species, events);
        }
    }
    pressed.start && world.prep.loadout().is_some() && crate::hunt::screen_done(world)
}

/// What a card says of a weapon: its reach, how far it is heard, and the
/// reputation it multiplies by.
fn lines(world: &World, weapon: Weapon) -> [String; 3] {
    let t = &world.tuning;
    let (reach, noise) = match weapon {
        Weapon::Rifle => (format!("REACH {} YD", t.rifle.range), t.rifle.noise),
        Weapon::Shotgun => (
            format!("REACH {} YD", t.weapons.range),
            t.weapons.shot_noise,
        ),
        Weapon::Knife => ("REACH ARM'S LENGTH".to_string(), t.weapons.knife_noise),
    };
    [
        reach,
        format!("HEARD {noise} YD"),
        format!("REP X{:.1}", t.weapons.multiplier(weapon)),
    ]
}

pub fn draw(world: &World, d: &mut DrawList) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    d.rect(Rect::new(0.0, 0.0, w, h), INK.with_alpha(200))
        .tag("prep", 0);
    let center = |text: &str, scale: f32| (w - text.len() as f32 * 8.0 * scale) / 2.0;

    let title = "READY FOR THE SWAMP";
    say(d, vec2(center(title, 2.0), 10.0), title, CREAM, "prep");
    let bank = &world.bank;
    let line = format!(
        "REP {}   CASH ${}   HUNTS {}",
        bank.rep, bank.cash, bank.hunts
    );
    say(d, vec2(center(&line, 2.0), 32.0), &line, YELLOW, "bank");

    draw_conditions(world, d);

    let pick = "PICK TWO";
    say_small(d, vec2(center(pick, 1.0), 154.0), pick, CREAM, "prep");

    for (i, weapon) in owned(world).into_iter().enumerate() {
        let rect = card(i);
        let slot = world
            .prep
            .loadout()
            .and_then(|pair| pair.iter().position(|w| *w == weapon))
            .or_else(|| world.prep.picks.iter().position(|w| *w == weapon));
        let picked = world.prep.picks.contains(&weapon);
        let (fill, edge) = if picked {
            (Color::hex(0x3a4a3f), YELLOW)
        } else {
            (Color::hex(0x2a2e3a), GREY)
        };
        d.rect(rect, fill).tag("card", i as u32);
        d.rect_outline(rect, edge).tag("card", i as u32);
        let name = weapon.name();
        let x = rect.x + (rect.w - name.len() as f32 * 16.0) / 2.0;
        say(d, vec2(x, rect.y + 8.0), name, CREAM, "card");
        for (k, text) in lines(world, weapon).iter().enumerate() {
            let x = rect.x + (rect.w - text.len() as f32 * 8.0) / 2.0;
            say_small(
                d,
                vec2(x, rect.y + 32.0 + k as f32 * 13.0),
                text,
                CREAM,
                "card",
            );
        }
        let key = format!("KEY {}", i + 1);
        let x = rect.x + (rect.w - key.len() as f32 * 8.0) / 2.0;
        say_small(d, vec2(x, rect.y + rect.h - 13.0), &key, GREY, "card");
        if let (true, Some(slot)) = (picked, slot) {
            let badge = Rect::new(rect.x + rect.w - 22.0, rect.y - 8.0, 26.0, 22.0);
            d.rect(badge, YELLOW).tag("slot", i as u32);
            let text = format!("{}", slot + 1);
            d.text_scaled(vec2(badge.x + 5.0, badge.y + 3.0), text, 2, INK)
                .tag("slot", i as u32);
        }
    }

    draw_tags(world, d);

    let hint = "1 2 3 WEAPONS   ARROWS TIME AND LAUNCH   0 JOURNAL";
    say_small(d, vec2(center(hint, 1.0), 304.0), hint, CREAM, "prep");
    let go = "ENTER TO LAUNCH THE BOAT";
    let ready = world.prep.loadout().is_some();
    let color = if ready { YELLOW } else { GREY };
    say(d, vec2(center(go, 2.0), 326.0), go, color, "launch_prompt");
}

/// What a tag's button says: its key and species, then its price, or that it
/// is owned, or the reputation the Warden wants first.
fn tag_line(world: &World, i: usize, species: Species) -> (String, Color) {
    let name = species.name().to_uppercase();
    let key = tag_key(world, i);
    match tags::offer(&world.bank, &world.tuning.species, species) {
        Offer::Owned | Offer::Licensed => (format!("{name} TAG  OWNED"), YELLOW),
        Offer::Buy(cost) => (format!("{key}  BUY {name} TAG  ${cost}"), CREAM),
        Offer::Short(cost) => (format!("{key}  {name} TAG  ${cost}"), GREY),
        Offer::NeedRep(rep) => (format!("{name} TAG  NEEDS {rep} REP"), GREY),
    }
}

/// The tags for sale, a button each.
fn draw_tags(world: &World, d: &mut DrawList) {
    let sale = tags::for_sale(&world.tuning.species);
    for (i, species) in sale.iter().enumerate() {
        let rect = tag_button(i, sale.len());
        let (text, color) = tag_line(world, i, *species);
        let owned = world.bank.tags.contains(species);
        let (fill, edge) = if owned {
            (Color::hex(0x3a4a3f), YELLOW)
        } else {
            (Color::hex(0x2a2e3a), GREY)
        };
        d.rect(rect, fill).tag("tag", i as u32);
        d.rect_outline(rect, edge).tag("tag", i as u32);
        let x = rect.x + (rect.w - text.len() as f32 * 8.0) / 2.0;
        say_small(d, vec2(x, rect.y + 7.0), &text, color, "tag");
    }
}

/// What a part of the day says of who is out.
pub fn blurb(part: Part) -> &'static str {
    match part {
        Part::Dawn => "DEER UP AND FEEDING. FIRST LIGHT.",
        Part::Day => "DEER BEDDED IN THE BRUSH AND JUMPY. GATOR SUNNING.",
        Part::Dusk => "DEER UP AND FEEDING. LIGHT GOING.",
        Part::Night => "HOGS OUT AND BOLD. GATOR HUNTING. REP X1.25.",
    }
}

/// The color a kind of ground is drawn in on the chart.
fn chart_color(kind: Option<&str>) -> Color {
    match kind {
        Some("woods") => Color::hex(0x23402e),
        Some("water") => Color::hex(0x2b4f6e),
        Some("shallows") => Color::hex(0x4f7d8c),
        Some("mud") => Color::hex(0x6b5340),
        Some("trail") => Color::hex(0x9a8a62),
        Some("brush") => Color::hex(0x8a8a48),
        Some("boardwalk") => Color::hex(0x8a6a4a),
        _ => Color::hex(0x5e8a44),
    }
}

/// A launch's place on the chart.
pub fn chart_point(world: &World, index: usize) -> Option<Vec2> {
    let at = crate::hunt::launch_point(&world.map, index)?;
    let (x, y, cell) = CHART;
    let (cw, _) = world.map.cell_size();
    Some(vec2(x, y) + at * (cell / cw as f32))
}

/// The conditions: the chart with its launches and the wind over it, the
/// parts of the day, and the launches.
fn draw_conditions(world: &World, d: &mut DrawList) {
    let (x0, y0, cell) = CHART;
    let map = &world.map;
    // The ground, a rect a run of one kind along a row.
    for row in 0..map.height() {
        let mut col = 0;
        while col < map.width() {
            let kind = map.kind(Cell::new(col, row));
            let mut end = col + 1;
            while end < map.width() && map.kind(Cell::new(end, row)) == kind {
                end += 1;
            }
            let rect = Rect::new(
                x0 + col as f32 * cell,
                y0 + row as f32 * cell,
                (end - col) as f32 * cell,
                cell,
            );
            d.rect(rect, chart_color(kind)).tag("chart", row);
            col = end;
        }
    }
    let chart = Rect::new(
        x0,
        y0,
        map.width() as f32 * cell,
        map.height() as f32 * cell,
    );
    d.rect_outline(chart, GREY).tag("chart", 0);
    // The launches, numbered, the picked one yellow.
    for (k, index) in launches(world).into_iter().enumerate() {
        let Some(at) = chart_point(world, index) else {
            continue;
        };
        let picked = index == world.prep.launch;
        let color = if picked { YELLOW } else { CREAM };
        d.rect(Rect::centered(at, 5.0, 5.0), INK)
            .tag("chart_launch", index as u32);
        d.rect(Rect::centered(at, 3.0, 3.0), color)
            .tag("chart_launch", index as u32);
        let label = format!("{}", k + 1);
        let off = vec2(4.0, -4.0);
        say_small(d, at + off, &label, color, "chart_launch");
    }
    // The wind: an arrow across the chart the way it blows, longer the
    // stronger; a ring in a calm.
    let middle = chart.center();
    let wind = &world.wind;
    if wind.calm(&world.tuning.wind) {
        let points = crate::noise::circle_points(middle, 6.0);
        d.stroke(&points, 1.0, CREAM).closed().tag("wind_arrow", 0);
    } else {
        let blow = wind.blow();
        let length = 12.0 + 22.0 * wind.strength;
        let tail = middle - blow * length;
        let tip = middle + blow * length;
        let side = blow.perpendicular();
        d.line(tail, tip, INK).tag("wind_arrow", 0);
        d.line(tail + vec2(1.0, 0.0), tip + vec2(1.0, 0.0), CREAM)
            .tag("wind_arrow", 0);
        let head = [
            tip + blow * 3.0,
            tip - blow * 5.0 + side * 5.0,
            tip - blow * 5.0 - side * 5.0,
        ];
        d.polygon(&head, CREAM).tag("wind_arrow", 0);
    }
    let words = format!("WIND {}", wind.words(&world.tuning.wind));
    say_small(d, vec2(x0, chart.y + chart.h + 6.0), &words, CREAM, "wind");

    // The parts of the day.
    say_small(d, vec2(212.0, 50.0), "TIME", GREY, "time");
    for (i, part) in Part::ALL.into_iter().enumerate() {
        let rect = time_button(i);
        let picked = part == world.prep.part;
        let (fill, edge, ink) = if picked {
            (Color::hex(0x3a4a3f), YELLOW, YELLOW)
        } else {
            (Color::hex(0x2a2e3a), GREY, CREAM)
        };
        d.rect(rect, fill).tag("time", i as u32);
        d.rect_outline(rect, edge).tag("time", i as u32);
        let name = part.name();
        let x = rect.x + (rect.w - name.len() as f32 * 8.0) / 2.0;
        say_small(d, vec2(x, rect.y + 6.0), name, ink, "time");
    }
    let blurb = blurb(world.prep.part);
    say_small(d, vec2(212.0, 88.0), blurb, CREAM, "time_blurb");

    // The launches.
    say_small(d, vec2(212.0, 104.0), "LAUNCH", GREY, "launch");
    for (k, index) in launches(world).into_iter().enumerate() {
        let rect = launch_button(k);
        let picked = index == world.prep.launch;
        let (fill, edge, ink) = if picked {
            (Color::hex(0x3a4a3f), YELLOW, YELLOW)
        } else {
            (Color::hex(0x2a2e3a), GREY, CREAM)
        };
        d.rect(rect, fill).tag("launch", index as u32);
        d.rect_outline(rect, edge).tag("launch", index as u32);
        let name = format!("{} {}", k + 1, LAUNCHES[index].name);
        let x = rect.x + (rect.w - name.len() as f32 * 8.0) / 2.0;
        say_small(d, vec2(x, rect.y + 6.0), &name, ink, "launch");
    }
}
