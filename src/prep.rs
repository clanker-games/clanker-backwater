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
//! Prep grows again in M6 (the time of day and the launch); for now it is the
//! loadout, the tags, the bank to look at, and the wind the hunt will have (M4).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::Species;
use crate::hud::{CREAM, GREY, INK, YELLOW, say, say_small};
use crate::tags::{self, Offer};
use crate::weapons::Weapon;
use crate::{Event, World};

/// The picks so far, in the order they were made.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Prep {
    pub picks: Vec<Weapon>,
}

impl Prep {
    /// Prep offering a loadout again.
    pub fn new(loadout: [Weapon; 2]) -> Prep {
        Prep {
            picks: loadout.to_vec(),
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
    let (w, h, gap) = (184.0, 120.0, 20.0);
    let x = (640.0 - (3.0 * w + 2.0 * gap)) / 2.0 + i as f32 * (w + gap);
    Rect::new(x, 100.0, w, h)
}

/// The button of the `i`th tag for sale, of `count`, in the canvas.
pub fn tag_button(i: usize, count: usize) -> Rect {
    let (w, h, gap) = (220.0, 26.0, 20.0);
    let all = count as f32 * w + count.saturating_sub(1) as f32 * gap;
    let x = (640.0 - all) / 2.0 + i as f32 * (w + gap);
    Rect::new(x, 232.0, w, h)
}

/// The digit that buys the `i`th tag for sale: after the weapons'.
pub fn tag_key(world: &World, i: usize) -> usize {
    owned(world).len() + 1 + i
}

/// One step of prep; true when Enter launches the hunt.
pub fn step(world: &mut World, pressed: &Input, events: &mut Vec<Event>) -> bool {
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

    let title = "PICK TWO FOR THE SWAMP";
    say(d, vec2(center(title, 2.0), 28.0), title, CREAM, "prep");
    let bank = &world.bank;
    let line = format!(
        "REP {}   CASH ${}   HUNTS {}",
        bank.rep, bank.cash, bank.hunts
    );
    say(d, vec2(center(&line, 2.0), 62.0), &line, YELLOW, "bank");
    let wind = format!("WIND {}", world.wind.words(&world.tuning.wind));
    say_small(d, vec2(center(&wind, 1.0), 86.0), &wind, CREAM, "wind");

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
        say(d, vec2(x, rect.y + 14.0), name, CREAM, "card");
        for (k, text) in lines(world, weapon).iter().enumerate() {
            let x = rect.x + (rect.w - text.len() as f32 * 8.0) / 2.0;
            say_small(
                d,
                vec2(x, rect.y + 48.0 + k as f32 * 16.0),
                text,
                CREAM,
                "card",
            );
        }
        let key = format!("KEY {}", i + 1);
        let x = rect.x + (rect.w - key.len() as f32 * 8.0) / 2.0;
        say_small(d, vec2(x, rect.y + rect.h - 16.0), &key, GREY, "card");
        if let (true, Some(slot)) = (picked, slot) {
            let badge = Rect::new(rect.x + rect.w - 22.0, rect.y - 8.0, 26.0, 22.0);
            d.rect(badge, YELLOW).tag("slot", i as u32);
            let text = format!("{}", slot + 1);
            d.text_scaled(vec2(badge.x + 5.0, badge.y + 3.0), text, 2, INK)
                .tag("slot", i as u32);
        }
    }

    draw_tags(world, d);

    let hint = "CLICK A CARD OR PRESS 1 2 3     0 FOR THE JOURNAL";
    say_small(d, vec2(center(hint, 1.0), 272.0), hint, CREAM, "prep");
    let go = "ENTER TO LAUNCH THE BOAT";
    let ready = world.prep.loadout().is_some();
    let color = if ready { YELLOW } else { GREY };
    say(d, vec2(center(go, 2.0), 296.0), go, color, "launch_prompt");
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
        say_small(d, vec2(x, rect.y + 9.0), &text, color, "tag");
    }
}
