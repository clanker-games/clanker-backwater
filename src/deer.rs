//! What is the deer's own: a plant eater. It grazes with its head down and
//! looks up now and then, goes on alert at what it notices, and runs from what
//! comes close or sounds close. A deer in flight is a stampede: a noise that
//! puts the rest of the herd to flight, and that a hog hears.
//!
//! | Stimulus | The deer |
//! |---|---|
//! | Inside `react`, or a clear noise | Flees from it |
//! | A loud noise, a shot | Flees the clearing for good |
//! | Inside `aware`, or a faint noise | Alert, facing it, until it calms |

use engine::prelude::*;

use crate::animals::{self, Animal, Ctx, Sensed, SpeciesTuning, State};
use crate::noise::NoiseKind;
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
        animals::flee_from(animal, s.hunter_pos, false, events);
    } else if s.noise >= noise.loud {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animals::flee_from(animal, s.noise_pos, true, events);
    } else if s.noise >= noise.clear {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animals::flee_from(animal, s.noise_pos, false, events);
    } else if s.aware {
        // It has seen the hunter: it stands and stares while the hunter is there.
        animal.meet(ctx.hunter);
        animal.target = s.hunter_pos;
        animal.begin(State::Alert, events);
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if s.noise >= noise.faint {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.target = s.noise_pos;
        animal.begin(State::Alert, events);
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
/// it wanders a few yards with its head down.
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
    if animal.head_down && animal.goal.is_none() && ctx.rng.chance(0.5) {
        let angle = ctx
            .rng
            .range_f32(-std::f32::consts::PI, std::f32::consts::PI);
        let goal = animal.pos + Vec2::from_angle(angle) * yd(row.wander);
        if animals::passable(ctx, goal, false, false) {
            animal.goal = Some(goal);
        }
    }
}

/// Running: from the hunter while it is close, from what it heard for a while,
/// and away for good after a shot. Its running is a noise.
fn flee(animal: &mut Animal, s: &Sensed, row: &SpeciesTuning, ctx: &mut Ctx) {
    if s.react {
        animal.target = s.hunter_pos;
        animal.timer = 0;
    }
    if s.noise >= ctx.noise.loud {
        animal.leaving = true;
        animal.target = s.noise_pos;
    }
    if animal.stampede_in == 0 {
        ctx.noises
            .animal(animal.id, animal.pos, row.stampede, NoiseKind::Stampede);
        animal.stampede_in = steps(row.stampede_every);
    } else {
        animal.stampede_in -= 1;
    }
    animals::flee_step(animal, row, ctx);
    if !animal.leaving && animal.timer >= steps(row.flee_time) {
        animal.state = State::Alert;
        animal.timer = 0;
    }
}
