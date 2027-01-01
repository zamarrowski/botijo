use crate::core::geometry::{Point, lerp};

/// What changes from one frame to the next, as plain numbers.
pub(super) trait Numbers {
    fn numbers(&self) -> &[f64];
}

impl Numbers for Point {
    fn numbers(&self) -> &[f64] {
        self
    }
}

impl Numbers for Vec<Point> {
    fn numbers(&self) -> &[f64] {
        self.as_flattened()
    }
}

/// How far some numbers are from where a straight line would put them.
fn stray_of(from: &[f64], to: &[f64], amount: f64, numbers: &[f64]) -> f64 {
    if [from, to].iter().any(|end| end.len() != numbers.len()) {
        return f64::INFINITY;
    }

    from.iter()
        .zip(to)
        .zip(numbers)
        .map(|((from, to), number)| (number - lerp(*from, *to, amount)).abs())
        .fold(0.0, f64::max)
}

struct Line<'a, T> {
    frames: &'a [T],
    times: &'a [f64],
    tolerance: f64,
}

impl<T: Numbers> Line<'_, T> {
    /// Breaks the line from one frame to another where it is the furthest from
    /// the truth, and then each of its halves.
    fn split(&self, from: usize, to: usize, keys: &mut Vec<usize>) {
        let Self { frames, times, .. } = self;
        let [start, end] = [from, to].map(|frame| frames[frame].numbers());
        let span = times[to] - times[from];
        let mut worst = self.tolerance;
        let mut turn = None;

        for at in from + 1..to {
            let amount = (times[at] - times[from]) / span;
            let stray = stray_of(start, end, amount, frames[at].numbers());

            if stray > worst {
                worst = stray;
                turn = Some(at);
            }
        }

        if let Some(turn) = turn {
            self.split(from, turn, keys);
            self.split(turn, to, keys);
        } else {
            keys.push(from);
        }
    }
}

/// Frames that are enough to tell the whole movement: the ones in between are
/// where a straight line would put them, give or take the tolerance.
pub(super) fn keyframes_of<T: Numbers>(frames: &[T], times: &[f64], tolerance: f64) -> Vec<usize> {
    let last = frames.len() - 1;
    let mut keys = Vec::new();

    Line { frames, times, tolerance }.split(0, last, &mut keys);
    keys.push(last);
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(track: &[f64], times: &[f64], tolerance: f64) -> Vec<usize> {
        let frames: Vec<Point> = track.iter().map(|value| [*value, 0.0]).collect();

        keyframes_of(&frames, times, tolerance)
    }

    const EVENLY: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

    #[test]
    fn should_tell_a_straight_line_with_its_two_ends() {
        assert_eq!(keys(&[0.0, 1.0, 2.0, 3.0, 4.0], &EVENLY, 0.01), [0, 4]);
    }

    #[test]
    fn should_keep_the_frames_where_something_turns() {
        assert_eq!(keys(&[0.0, 5.0, 10.0, 5.0, 0.0], &EVENLY, 0.01), [0, 2, 4]);
    }

    #[test]
    fn should_ignore_what_nobody_would_notice() {
        assert_eq!(keys(&[0.0, 0.1, 0.0, -0.1, 0.0], &EVENLY, 0.2), [0, 4]);
    }

    #[test]
    fn should_know_that_frames_are_not_always_the_same_time_apart() {
        let track = [0.0, 1.0, 4.0];

        assert_eq!(keys(&track, &[0.0, 0.25, 1.0], 0.01), [0, 2]);
        assert_eq!(keys(&track, &[0.0, 0.5, 1.0], 0.01), [0, 1, 2]);
    }

    #[test]
    fn should_never_draw_a_line_between_things_of_a_different_kind() {
        let track = [vec![[0.0; 2]; 2], vec![[0.0; 2]], vec![[0.0; 2]; 2]];

        assert_eq!(keyframes_of(&track, &[0.0, 0.5, 1.0], 100.0), [0, 1, 2]);
    }
}
