use crate::{
    core::{
        geometry::{Point, mix_points},
        traits::Eyes,
    },
    motion::pose::Pose,
    render::{
        eyes::{Gaze, gaze_of},
        glyphs::Glyph,
    },
};

/// The eyes that a bot is about to have.
#[derive(Clone, Debug)]
pub(crate) struct Goal {
    pub(crate) gaze: Gaze,
    shape: [f64; 5],
}

/// What is left when nobody can tell that there is something left.
const DONE: f64 = 0.001;
const WIDER: f64 = 0.14;
const SHUT: f64 = 0.86;

/// Eyes keep their shape most of the time. Then the goal stays the same.
pub(crate) fn goal_of(
    goal: Option<Goal>,
    eyes: Eyes,
    pose: &Pose,
    time: f64,
    glyph: Option<Glyph>,
) -> Goal {
    let shape = [pose.open, pose.wink, pose.wide, pose.slant, pose.arc];
    let is_same = |goal: &Goal| {
        glyph != Some(Glyph::Swirl)
            && goal.shape.iter().zip(shape).all(|(value, now)| (value - now).abs() < DONE)
    };

    goal.filter(is_same).unwrap_or_else(|| Goal { shape, gaze: gaze_of(eyes, pose, time, glyph) })
}

/// Takes an eye closer to another one. Returns `false` once it is the same.
fn approach(from: &mut Vec<Point>, to: &[Point], amount: f64) -> bool {
    let mut left = 0.0_f64;

    for (point, goal) in from.iter_mut().zip(to) {
        left = left.max((goal[0] - point[0]).abs()).max((goal[1] - point[1]).abs());
        *point = mix_points(*point, *goal, amount);
    }

    let is_there = left < DONE;

    if is_there {
        from.clear();
        from.extend_from_slice(to);
    }

    !is_there
}

/// Every eye has as many points, so any pair can turn into any other. Returns
/// `false` once it has.
pub(crate) fn chase_gaze(from: &mut Gaze, to: &Gaze, amount: f64) -> bool {
    let [left, right] = from;

    approach(left, &to[0], amount) | approach(right, &to[1], amount)
}

/// `lid` goes from 0, wide open, to 1, shut.
pub(crate) fn blinking(gaze: &Gaze, lid: f64) -> Gaze {
    let mut gaze = gaze.clone();

    if lid > 0.0 {
        for [x, y] in gaze.iter_mut().flatten() {
            *x *= 1.0 + lid * WIDER;
            *y *= 1.0 - lid * SHUT;
        }
    }

    gaze
}
