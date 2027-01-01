use super::{loops::Routine, straight::is_straight};
use crate::{
    core::geometry::whole,
    engine::Bot,
    options::{Animate, Options},
    render::rig::Rig,
    svg::{frame::film_frame, nodes::Frame},
};

/// A bot filmed for a while.
pub(super) struct Film {
    pub(super) rig: Rig,
    pub(super) seconds: f64,
    /// When each frame is shown. It ends at 1, and a few more close the loop.
    pub(super) times: Vec<f64>,
    pub(super) frames: Vec<Frame>,
}

/// In each second.
const STEPS: f64 = 30.0;
const WARM_UP: f64 = 1.0;
const SEAM: usize = 12;
const LONGEST: usize = 8;

fn step(bot: &mut Bot) {
    bot.advance(1.0 / STEPS);
}

/// Steps that are enough to tell the whole film. A straight line between them
/// can replace the rest.
fn cut(shots: &[Bot], length: usize) -> Vec<usize> {
    let mut steps = vec![0];
    let mut last = 0;

    for step in 1..shots.len() {
        let is_seam = step <= SEAM || step >= length;
        let span = step + 1 - last;
        let amount = (step - last) as f64 / span as f64;
        let is_spare = !is_seam
            && span <= LONGEST
            && is_straight(&shots[last], &shots[step], &shots[step + 1], amount);

        if !is_spare {
            steps.push(step);
            last = step;
        }
    }

    steps
}

/// Films a bot with the engine that moves it in a window.
pub(super) fn shoot(options: &Options, Routine { state, seconds }: &Routine) -> Film {
    let alive = options.clone().state(state.clone()).animate(Animate::Always).speed(1.0);
    // It turns to what it looks at while it warms up, as it does on the web.
    let mut bot = Bot::new(alive.look_at(None));

    bot.look_at(options.look_at);
    bot.posture.time += WARM_UP;
    bot.posture.since += WARM_UP;

    for _ in 0..(WARM_UP * STEPS) as usize {
        step(&mut bot);
    }

    let length = whole(seconds * STEPS) as usize;
    let shots: Vec<Bot> = (0..=length + SEAM)
        .map(|_| {
            step(&mut bot);
            bot.clone()
        })
        .collect();
    let steps = cut(&shots, length);

    Film {
        rig: bot.drawing().rig,
        seconds: *seconds,
        times: steps.iter().map(|step| *step as f64 / length as f64).collect(),
        frames: steps.iter().map(|step| film_frame(&shots[*step].drawing())).collect(),
    }
}
