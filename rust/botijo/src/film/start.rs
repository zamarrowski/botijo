use super::outline::read_from;
use crate::core::{
    geometry::Point,
    matrix::{ORIGIN, SAME, carry, fit_of, middle_of, spread_of},
};

const ALIKE: f64 = 0.25;

/// How far the points of two outlines are, on average and squared.
fn distance_of(from: &[Point], to: &[Point]) -> f64 {
    let sum: f64 = from
        .iter()
        .zip(to)
        .map(|([x, y], [to_x, to_y])| (x - to_x).powi(2) + (y - to_y).powi(2))
        .sum();

    sum / from.len() as f64
}

/// The point where an outline has to start to match another one. A body that
/// rolls ends up looking the same, but with its points somewhere else. If it
/// would not look the same it has not rolled, and every point is in its place.
pub(super) fn start_of(outline: &[Point], goal: &[Point]) -> usize {
    let shape = carry(SAME, goal, middle_of(goal));
    let spread = spread_of(&shape, ORIGIN);
    let centred = carry(SAME, outline, middle_of(outline));
    let stray_from = |read: &[Point]| {
        let placed = carry(fit_of(&shape, spread, read, ORIGIN), &shape, ORIGIN);

        distance_of(&placed, read)
    };
    let limit = stray_from(&centred) + ALIKE;
    let mut best = (0, f64::INFINITY);

    for start in 0..outline.len() {
        let read = read_from(&centred, start);
        let distance = distance_of(&shape, &read);

        if distance < best.1 && stray_from(&read) <= limit {
            best = (start, distance);
        }
    }

    best.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::geometry::TAU;

    const COUNT: u32 = 24;
    const STEP: f64 = TAU / 24.0;

    /// A body with as many bumps as asked for, all of them alike or not.
    fn body(turn: f64, bumps: f64, uneven: f64) -> Vec<Point> {
        (0..COUNT)
            .map(|index| {
                let angle = f64::from(index) * STEP;
                let radius = 40.0 + (angle * bumps).cos() * 6.0 + angle.cos() * uneven;

                [50.0 + (angle + turn).cos() * radius, 50.0 + (angle + turn).sin() * radius]
            })
            .collect()
    }

    #[test]
    fn should_find_where_a_body_starts_after_rolling_to_another_side() {
        assert_eq!(start_of(&body(TAU / 4.0, 4.0, 0.0), &body(0.0, 4.0, 0.0)), 18);
        assert_eq!(start_of(&body(TAU / 3.0 + 0.05, 3.0, 0.0), &body(0.0, 3.0, 0.0)), 16);
    }

    #[test]
    fn should_let_a_wheel_turn_without_anybody_noticing() {
        assert_eq!(start_of(&body(STEP * 5.0, 0.0, 0.0), &body(0.0, 0.0, 0.0)), 19);
    }

    #[test]
    fn should_leave_the_points_of_a_body_that_only_tilts_in_their_place() {
        assert_eq!(start_of(&body(STEP * 2.0, 2.0, 8.0), &body(0.0, 2.0, 8.0)), 0);
        assert_eq!(start_of(&body(TAU / 4.0, 4.0, 8.0), &body(0.0, 4.0, 8.0)), 0);
    }

    #[test]
    fn should_not_mind_that_a_body_is_squashed_or_somewhere_else() {
        let squashed: Vec<Point> =
            body(TAU / 4.0, 4.0, 0.0).iter().map(|[x, y]| [x * 1.2, y - 20.0]).collect();

        assert_eq!(start_of(&squashed, &body(0.0, 4.0, 0.0)), 18);
    }
}
