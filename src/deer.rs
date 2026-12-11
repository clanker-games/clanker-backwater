//! What is the deer's own: a plant eater. It grazes with its head down and
//! looks up now and then, goes on alert at what it notices, and runs from what
//! comes close, sounds close or smells close. It is led by its nose: it
//! wanders into the wind as it grazes, so it smells what is ahead of it, and at
//! half a nose of scent it raises its head into the wind, at a full one it runs
//! from where the scent comes. The swamp rabbit is a plant eater too and thinks
//! the same, by its own row: quicker to hear, slower to smell, and its bolting
//! is a small noise that can put a deer up. A deer in flight is a stampede: a noise that
//! puts the rest of the herd to flight, and that a hog hears; through the
//! shallows it is a splash, which a gator hears.
//!
//! | Stimulus | The deer |
//! |---|---|
//! | Inside `react`, or a clear noise | Flees from it |
//! | A loud noise, a shot | Flees the clearing for good |
//! | A full nose of scent | Flees from up the wind |
//! | Inside `aware`, half a nose of scent, or a faint noise | Alert, facing it, until it calms |
//!
//! At midday (M6, `daytime.rs`) the deer is bedded and hair-triggered: it lies
//! up in the brush and does not wander, and what would put it on alert puts it
//! to flight.

use engine::prelude::*;

use crate::animals::{self, Animal, Ctx, Sensed, SpeciesTuning, State, Why};
use crate::{Event, steps, yd};

pub fn think(
    animal: &mut Animal,
    s: &Sensed,
    row: &SpeciesTuning,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    animal.timer += 1;
    if animal.state == State::Flee {
        flee(animal, s, row, ctx);
        return;
    }

    let noise = ctx.noise;
    if s.react {
        animal.meet(ctx.hunter);
        animal.because(Why::Sight, s);
        animals::flee_from(animal, s.hunter_pos, false, events);
    } else if s.noise >= noise.loud {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.because(Why::Noise, s);
        animals::flee_from(animal, s.noise_pos, true, events);
    } else if s.noise >= noise.clear {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.because(Why::Noise, s);
        animals::flee_from(animal, s.noise_pos, false, events);
    } else if s.scent >= ctx.scent.react {
        // The hunter's scent, full: it runs from where it comes, and its nose
        // starts again from the alert, so it runs again only if it smells more.
        animal.meet(ctx.hunter);
        animal.nose = ctx.scent.alert;
        animal.because(Why::Scent, s);
        animals::flee_from(animal, s.scent_from, false, events);
    } else if row.skittish && (s.aware || s.scent >= ctx.scent.alert || s.noise >= noise.faint) {
        // Hair-triggered (a variant, M6): what would put it on alert puts it
        // to flight from that.
        let (why, from) = if s.aware {
            (Why::Sight, s.hunter_pos)
        } else if s.scent >= ctx.scent.alert {
            (Why::Scent, s.scent_from)
        } else {
            (Why::Noise, s.noise_pos)
        };
        if why != Why::Noise || s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.because(why, s);
        animals::flee_from(animal, from, false, events);
    } else if s.aware {
        // It has seen the hunter: it stands and stares while the hunter is there.
        animal.meet(ctx.hunter);
        animal.target = s.hunter_pos;
        if animal.state != State::Alert {
            animal.because(Why::Sight, s);
        }
        animal.begin(State::Alert, events);
        animal.sniffing = false;
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if s.scent >= ctx.scent.alert {
        // Half a nose: head up into the wind, testing it.
        animal.meet(ctx.hunter);
        animal.target = s.scent_from;
        if animal.state != State::Alert {
            animal.because(Why::Scent, s);
        }
        animal.begin(State::Alert, events);
        animal.sniffing = true;
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if s.noise >= noise.faint {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.target = s.noise_pos;
        if animal.state != State::Alert {
            animal.because(Why::Noise, s);
        }
        animal.begin(State::Alert, events);
        animal.sniffing = false;
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if animal.state == State::Alert {
        animal.face(animal.target, row.turn);
        if animal.timer >= steps(row.calm) {
            calm(animal, row, ctx);
        }
    } else {
        graze(animal, row, ctx);
    }
}

/// Back to grazing, head up a moment first.
pub fn calm(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx) {
    animal.state = State::Graze;
    animal.timer = 0;
    animal.head_down = false;
    animal.head_in = steps(ctx.rng.range_f32(row.look[0], row.look[1]));
}

/// Grazing: the head goes down for a while and up for a while, and now and then
/// it wanders a few yards with its head down, into the wind by its `upwind`.
pub fn graze(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx) {
    if let Some(goal) = animal.goal {
        let to = goal - animal.pos;
        let speed = if animal.head_down {
            row.walk * 0.5
        } else {
            row.walk
        };
        if to.length() < 2.0 || animals::go(animal, to, speed, row.turn, ctx, true) {
            animal.goal = None;
        }
        // An animal still in the woods walks on in with its head up.
        let in_woods = ctx
            .map
            .cell_at(animal.pos)
            .and_then(|cell| ctx.map.kind(cell))
            == Some("woods");
        if in_woods {
            animal.head_down = false;
            return;
        }
    }
    if animal.head_in > 0 {
        animal.head_in -= 1;
        return;
    }
    animal.head_down = !animal.head_down;
    let span = if animal.head_down {
        row.graze
    } else {
        row.look
    };
    animal.head_in = steps(ctx.rng.range_f32(span[0], span[1]));
    // Bedded (a variant, M6): it lies where it is, its head going up and
    // down, and wanders nowhere.
    if animal.head_down && animal.goal.is_none() && !row.bedded && ctx.rng.chance(0.5) {
        let angle = ctx
            .rng
            .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
        // The way it goes, drawn toward the wind: the fan narrows round the
        // way into the wind by `upwind` times the wind's strength.
        let lean = (row.upwind * ctx.wind.strength).clamp(0.0, 1.0);
        let angle = if lean > 0.0 && !ctx.wind.calm(ctx.wind_tuning) {
            animals::wrap((-ctx.wind.blow()).angle() + angle * (1.0 - lean))
        } else {
            angle
        };
        let goal = animal.pos + Vec2::from_angle(angle) * yd(row.wander);
        if animals::passable(ctx, goal, false, false) {
            animal.goal = Some(goal);
        }
    }
}

/// Running: from the hunter while it is close, from what it heard for a while,
/// and away for good after a shot. Its running is a noise (`animals.rs`).
fn flee(animal: &mut Animal, s: &Sensed, row: &SpeciesTuning, ctx: &mut Ctx) {
    if s.react {
        animal.target = s.hunter_pos;
        animal.timer = 0;
    }
    if s.noise >= ctx.noise.loud {
        animal.leaving = true;
        animal.target = s.noise_pos;
    }
    animals::flee_step(animal, row, ctx);
    if !animal.leaving && animal.timer >= steps(row.flee_time) {
        animal.state = State::Alert;
        animal.timer = 0;
    }
}
