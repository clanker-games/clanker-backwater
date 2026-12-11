//! What is the gator's own: an ambusher, and the pond's (design, "Animals",
//! M2). It lies under the water with only its eyes showing and drifts about
//! its place. It hears a splash with its keen `splash` hearing, so a run or a
//! roll through the shallows wakes it, and it hears little else. At a shot it
//! holds still. Inside its `aware` ring it goes on alert and watches; inside
//! `react` it stalks toward the hunter, in the water or up the bank no farther
//! than `land_reach` from it; inside `attack` it gapes for its `telegraph`, then
//! lunges at where the hunter stood. A bite holds the hunter in its death roll:
//! a roll breaks free, and if the hunter cannot, the roll ends in a second bite.
//! After a lunge, whether it bit or missed, it lies open for its `recover`, its
//! flank showing, where a blow does `flank` times as much. It goes back into the
//! water after.
//!
//! Old Deacon (M8, `trophies.rs`) on alert in the deep water goes under for
//! his `dive` and comes up somewhere else, between his rings from the hunter,
//! only bubbles showing where he swims; and his death roll drags the hunter
//! toward the deep water, to its edge.
//!
//! At midday (M6, `daytime.rs`) it basks: unaware, it hauls out onto the bank
//! and lies there in plain sight. After dark its rings are wider: it hunts
//! from the water.
//!
//! | Stimulus | The gator |
//! |---|---|
//! | Inside `attack` | Gapes, then lunges |
//! | Inside `react` | Stalks toward the hunter |
//! | A shot, or anything as loud but a splash | Holds still |
//! | A clear noise, as a splash is | Alert, turning to it |
//! | Inside `aware` | Alert, watching the hunter |
//! | A faint noise | Nothing |

use engine::prelude::*;

use crate::animals::{self, Animal, Ctx, Sensed, SpeciesTuning, State, Why, wrap};
use crate::hunter::RADIUS;
use crate::noise::NoiseKind;
use crate::terrain::{self, Ground};
use crate::{Event, steps, yd};

/// Radians a second the gator turns over in its death roll.
const SPIN: f32 = 12.0;

/// Whether the gator may be at a point: in the water, deep or shallow, or on
/// open ground no farther from it than `land_reach`; never in the woods.
pub fn may_be(ctx: &Ctx, row: &SpeciesTuning, point: Vec2) -> bool {
    if !ctx.area.contains(point) {
        return false;
    }
    match Ground::at(ctx.map, point) {
        Ground::Woods => false,
        ground if ground.wet() => true,
        _ => terrain::near_water(ctx.map, point, row.land_reach),
    }
}

pub fn think(
    animal: &mut Animal,
    s: &Sensed,
    row: &SpeciesTuning,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    animal.timer += 1;
    animal.dive_in = animal.dive_in.saturating_sub(1);
    if animal.under > 0 {
        return surface(animal, s, row, events);
    }
    match animal.state {
        State::SquareUp => gape(animal, s, row, ctx, events),
        State::Charge => lunge(animal, row, ctx, events),
        State::DeathRoll => death_roll(animal, row, ctx, events),
        State::Recover => {
            if animal.timer >= animal.until {
                if s.aware {
                    animal.target = s.hunter_pos;
                    animal.because(Why::Sight, s);
                    animal.begin(State::Alert, events);
                } else {
                    calm(animal, row, ctx, events);
                }
            }
        }
        _ => ambush(animal, s, row, ctx, events),
    }
    // Old Deacon, watching the hunter from the deep water, goes under (M8).
    if row.dive > 0.0
        && animal.dive_in == 0
        && s.hunter
        && matches!(animal.state, State::Alert | State::Investigate)
        && Ground::at(ctx.map, animal.pos) == Ground::Water
    {
        go_under(animal, s, row, ctx);
    }
    animal.head_down = Ground::at(ctx.map, animal.pos) == Ground::Water
        && matches!(
            animal.state,
            State::Graze | State::Alert | State::Investigate
        );
}

/// Lying in wait: what it sees and hears, by the table above.
fn ambush(
    animal: &mut Animal,
    s: &Sensed,
    row: &SpeciesTuning,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    let noise = ctx.noise;
    let splash = s.noise_kind == Some(NoiseKind::Splash);
    let shot = (s.noise_kind == Some(NoiseKind::Shot) && s.noise >= noise.faint)
        || (s.noise >= noise.loud && !splash);
    if s.attack {
        animal.meet(ctx.hunter);
        animal.target = s.hunter_pos;
        animal.because(Why::Sight, s);
        animal.still = 0;
        animal.begin(State::SquareUp, events);
    } else if s.react {
        animal.meet(ctx.hunter);
        animal.target = s.hunter_pos;
        if animal.state != State::Investigate {
            animal.because(Why::Sight, s);
        }
        animal.still = 0;
        animal.begin(State::Investigate, events);
        stalk(animal, row, ctx);
    } else if shot {
        // It holds: still where it is, waiting for what comes near.
        animal.because(Why::Noise, s);
        animal.still = steps(row.calm);
    } else if s.noise >= noise.clear {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.target = s.noise_pos;
        animal.still = 0;
        if animal.state != State::Alert {
            animal.because(Why::Noise, s);
        }
        animal.begin(State::Alert, events);
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if s.aware {
        animal.meet(ctx.hunter);
        animal.target = s.hunter_pos;
        animal.still = 0;
        if animal.state != State::Alert {
            animal.because(Why::Sight, s);
        }
        animal.begin(State::Alert, events);
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if matches!(animal.state, State::Alert | State::Investigate) {
        animal.begin(State::Alert, events);
        animal.face(animal.target, row.turn);
        if animal.timer >= steps(row.calm) {
            calm(animal, row, ctx, events);
        }
    } else {
        lurk(animal, row, ctx);
    }
}

/// Toward the hunter, slowly, as far as it may go; at the edge of that it
/// waits, facing the hunter.
fn stalk(animal: &mut Animal, row: &SpeciesTuning, ctx: &Ctx) {
    let to = animal.target - animal.pos;
    let blocked = to.length() < yd(row.attack * 0.5)
        || animals::go_by(animal, to, row.trot, row.turn, ctx, |ctx, point| {
            may_be(ctx, row, point)
        });
    if blocked {
        animal.face(animal.target, row.turn);
    }
}

/// Unaware: back into the water if it is on the bank, holding still a while
/// after a shot, and otherwise drifting from place to place about its home.
fn lurk(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx) {
    let ground = Ground::at(ctx.map, animal.pos);
    if !ground.wet() && !row.basking {
        animal.goal = Some(animal.home);
    }
    if animal.still > 0 {
        animal.still -= 1;
        return;
    }
    if let Some(goal) = animal.goal {
        let to = goal - animal.pos;
        let speed = if ground.wet() { row.walk } else { row.trot };
        let arrived = to.length() < yd(1.0)
            || animals::go_by(animal, to, speed, row.turn, ctx, |ctx, point| {
                may_be(ctx, row, point)
            });
        if arrived {
            animal.goal = None;
            animal.head_in = steps(ctx.rng.range_f32(row.graze[0], row.graze[1]));
        }
        return;
    }
    if animal.head_in > 0 {
        animal.head_in -= 1;
        return;
    }
    if row.basking {
        // In the sun at midday (M6): out of the water onto the nearest bank
        // the way it looks, and there it lies.
        if ground.wet() {
            let angle = ctx
                .rng
                .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
            animal.goal = bank(animal.home, angle, row, ctx);
        }
        animal.head_in = steps(ctx.rng.range_f32(row.graze[0], row.graze[1]));
        return;
    }
    for _ in 0..4 {
        let angle = ctx
            .rng
            .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
        let reach = ctx.rng.f32() * yd(row.wander);
        let point = animal.home + Vec2::from_angle(angle) * reach;
        if Ground::at(ctx.map, point).wet() && ctx.area.contains(point) {
            animal.goal = Some(point);
            break;
        }
    }
    animal.head_in = steps(ctx.rng.range_f32(row.graze[0], row.graze[1]));
}

/// The first dry ground from `from` along `angle`, no farther than its
/// `wander`, where it may lie: a yard onto the bank.
fn bank(from: Vec2, angle: f32, row: &SpeciesTuning, ctx: &Ctx) -> Option<Vec2> {
    let way = Vec2::from_angle(angle);
    let mut yards = 1.0;
    while yards <= row.wander {
        let point = from + way * yd(yards);
        if !ctx.area.contains(point) {
            return None;
        }
        if !Ground::at(ctx.map, point).wet() {
            let lie = from + way * yd(yards + 1.0);
            return [lie, point]
                .into_iter()
                .find(|at| may_be(ctx, row, *at) && !Ground::at(ctx.map, *at).wet());
        }
        yards += 1.0;
    }
    None
}

/// Back to lying in wait.
fn calm(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx, events: &mut Vec<Event>) {
    animal.hurried = false;
    animal.leaving = false;
    animal.begin(State::Graze, events);
    animal.goal = None;
    animal.head_in = steps(ctx.rng.range_f32(row.look[0], row.look[1]));
}

/// The warning: its jaws open wide and pale, turned on the hunter through the
/// first half of it. Then the lunge, a splash if it starts in the water.
fn gape(
    animal: &mut Animal,
    s: &Sensed,
    row: &SpeciesTuning,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    animal.shown = animal.timer;
    let telegraph = steps(row.telegraph);
    if s.hunter && animal.timer * 2 <= telegraph {
        animal.target = s.hunter_pos;
        animal.face(animal.target, row.turn * 3.0);
    }
    if animal.timer < telegraph {
        return;
    }
    if !s.hunter {
        calm(animal, row, ctx, events);
        return;
    }
    let to = animal.target - animal.pos;
    animal.charge_dir = if to.length() > 0.5 {
        to.normalized()
    } else {
        animal.facing()
    };
    animal.heading = animal.charge_dir.angle();
    animal.charge_left = to.length() + yd(row.overshoot);
    animal.begin(State::Charge, events);
    if Ground::at(ctx.map, animal.pos).wet() {
        events.push(Event::Splashed {
            x: animal.pos.x,
            y: animal.pos.y,
        });
    }
}

/// The lunge, short and fast in a straight line. A bite on a hunter who is not
/// safe seizes them; it ends there, past where the hunter stood, or where the
/// gator may go no farther.
fn lunge(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx, events: &mut Vec<Event>) {
    let step = yd(row.charge) * DT;
    let next = animal.pos + animal.charge_dir * step;
    if !may_be(ctx, row, next) {
        recover(animal, row, events);
        return;
    }
    animal.pos = next;
    animal.charge_left -= step;
    let reach = yd(row.radius + RADIUS);
    if !ctx.hunter.dead && animal.pos.distance(ctx.hunter.pos()) <= reach {
        let bit = ctx
            .hunter
            .take_hit(animal.charge_dir, ctx.hunter_tuning, events);
        if bit {
            if row.venom > 0 && !ctx.hunter.dead {
                ctx.hunter.poison(row.venom, steps(row.venom_every));
                events.push(Event::Envenomed {
                    animal: animal.id,
                    doses: row.venom,
                });
            }
            if ctx.hunter.dead || row.hold <= 0.0 {
                recover(animal, row, events);
            } else {
                ctx.hunter.held_by = Some(animal.id);
                ctx.hunter.knock_left = 0;
                animal.grip = ctx.hunter.pos() - animal.pos;
                animal.begin(State::DeathRoll, events);
                events.push(Event::Seized { animal: animal.id });
            }
            return;
        }
    }
    if animal.charge_left <= 0.0 {
        recover(animal, row, events);
    }
}

/// The hunter in its jaws, it rolls over and over; at the end of its `hold` it
/// bites again and lets go. A hunter who rolls free first takes no second bite.
fn death_roll(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx, events: &mut Vec<Event>) {
    if row.spins {
        animal.heading = wrap(animal.heading + SPIN * DT);
    }
    if ctx.hunter.held_by != Some(animal.id) {
        recover(animal, row, events);
        return;
    }
    if row.drag > 0.0 {
        drag(animal, row, ctx);
    }
    if animal.timer < steps(row.hold) {
        return;
    }
    let away = ctx.hunter.pos() - animal.pos;
    let away = if away.length() > 0.5 {
        away.normalized()
    } else {
        animal.facing()
    };
    ctx.hunter.held_by = None;
    ctx.hunter.safe = 0;
    ctx.hunter.take_hit(away, ctx.hunter_tuning, events);
    recover(animal, row, events);
}

/// Under the water for its `dive` (M8): a place to come up, in the water
/// between its `attack` and `react` rings from the hunter and away from where
/// it is; if there is none it waits a second and looks again.
fn go_under(animal: &mut Animal, s: &Sensed, row: &SpeciesTuning, ctx: &mut Ctx) {
    let (near, far) = (row.attack + 2.0, row.react.max(row.attack + 3.0));
    for _ in 0..16 {
        let angle = ctx
            .rng
            .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
        let yards = ctx.rng.range_f32(near, far);
        let at = s.hunter_pos + Vec2::from_angle(angle) * yd(yards);
        if may_be(ctx, row, at)
            && Ground::at(ctx.map, at).wet()
            && at.distance(animal.pos) > yd(4.0)
        {
            animal.under = steps(row.dive);
            animal.rise = Some(at);
            animal.head_down = true;
            return;
        }
    }
    animal.dive_in = steps(1.0);
}

/// Under the water: the dive runs out, and it comes up where it chose, on
/// alert and facing the hunter, with a splash.
fn surface(animal: &mut Animal, s: &Sensed, row: &SpeciesTuning, events: &mut Vec<Event>) {
    animal.under -= 1;
    animal.head_down = true;
    if animal.under > 0 {
        return;
    }
    if let Some(rise) = animal.rise.take() {
        animal.pos = rise;
    }
    animal.dive_in = steps(row.dive_every);
    animal.still = 0;
    if s.hunter {
        animal.target = s.hunter_pos;
        animal.heading = (s.hunter_pos - animal.pos).angle();
    }
    animal.begin(State::Alert, events);
    animal.timer = 0;
    events.push(Event::Splashed {
        x: animal.pos.x,
        y: animal.pos.y,
    });
}

/// Old Deacon's roll drags the hunter toward the nearest deep water at his
/// `drag` (M8), the hunter held where the bite took them, as far as the
/// water's edge: the hunter is never put in the deep water or the woods.
fn drag(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx) {
    let Some(deep) = deep_near(ctx, animal.pos) else {
        return;
    };
    let to = deep - animal.pos;
    if to.length() < yd(1.0) {
        return;
    }
    let next = animal.pos + to.normalized() * yd(row.drag) * DT;
    let held = next + animal.grip;
    let ground = Ground::at(ctx.map, held);
    if may_be(ctx, row, next)
        && ctx.area.contains(held)
        && ground != Ground::Water
        && ground != Ground::Woods
    {
        animal.pos = next;
        ctx.hunter.place(held);
    }
}

/// The middle of the nearest cell of deep water, ten cells about at most.
fn deep_near(ctx: &Ctx, at: Vec2) -> Option<Vec2> {
    let (cw, ch) = ctx.map.cell_size();
    let (mx, my) = ctx.map.at();
    let col = ((at.x - mx as f32) / cw as f32).floor() as i32;
    let row = ((at.y - my as f32) / ch as f32).floor() as i32;
    let mut best: Option<(Vec2, f32)> = None;
    for r in row - 10..=row + 10 {
        for c in col - 10..=col + 10 {
            if r < 0 || c < 0 || r >= ctx.map.height() as i32 || c >= ctx.map.width() as i32 {
                continue;
            }
            let cell = Cell::new(c as u32, r as u32);
            if ctx.map.kind(cell) != Some("water") {
                continue;
            }
            let middle = ctx.map.cell_rect(cell).center();
            let far = middle.distance(at);
            if best.is_none_or(|(_, b)| far < b) {
                best = Some((middle, far));
            }
        }
    }
    best.map(|(at, _)| at)
}

/// Open after its lunge: still, its flank showing.
fn recover(animal: &mut Animal, row: &SpeciesTuning, events: &mut Vec<Event>) {
    animal.stunned = false;
    animal.begin(State::Recover, events);
    animal.until = steps(row.recover);
}

/// The frame of its sprite: under the water with its eyes showing, out of it,
/// gaping, and belly up.
pub fn frame(animal: &Animal) -> u32 {
    match animal.state {
        State::Dead => 3,
        // The turtle holds on, jaws shut, with no roll.
        State::DeathRoll if animal.species == crate::animals::Species::Turtle => 2,
        State::DeathRoll => {
            if (animal.timer / 5).is_multiple_of(2) {
                3
            } else {
                1
            }
        }
        State::SquareUp | State::Charge => 2,
        _ if animal.head_down => 0,
        _ => 1,
    }
}
