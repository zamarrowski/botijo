use super::outline::Outline;
use crate::core::{
    geometry::{Point, TAU, whole},
    matrix::{Matrix, ORIGIN, SAME, carry, fit_of, inverse, middle_of, size_of, spread_of},
};

/// What puts a shape in its place, from the last thing done to the first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    /// Where its middle goes.
    pub(super) spot: Point,
    /// In radians.
    pub(super) turn: f64,
    /// Tangent of the angle.
    pub(super) skew: f64,
    pub(super) stretch: Point,
}

/// An outline that moves, told as a shape and where it goes.
#[derive(Clone, Debug)]
pub(super) struct Movement {
    pub(super) placements: Vec<Placement>,
    /// One shape for the whole film, or one for each frame if it bends.
    pub(super) shapes: Vec<Outline>,
}

/// How much an outline can bend and still pass for a shape that does not.
pub(super) const BEND: f64 = 0.2;

const TINY: f64 = 1e-4;

/// Turns the short way from where it was. Something too small to be seen does
/// not turn at all.
fn placement_of(fit: Matrix, spot: Point, before: Option<&Placement>) -> Placement {
    let (last, skew) = before.map_or((0.0, 0.0), |before| (before.turn, before.skew));
    let [a, b, c, d] = fit;
    let size = size_of(fit);

    if size < TINY {
        return Placement { spot, turn: last, skew, stretch: [0.0; 2] };
    }

    let turn = b.atan2(a);
    let width = a.hypot(b);

    Placement {
        spot,
        turn: turn + whole((last - turn) / TAU) * TAU,
        skew: (a * c + b * d) / size,
        stretch: [width, size / width],
    }
}

fn placements_of(fits: &[Matrix], middles: &[Point]) -> Vec<Placement> {
    let mut placements: Vec<Placement> = Vec::with_capacity(fits.len());

    for (fit, middle) in fits.iter().zip(middles) {
        placements.push(placement_of(*fit, *middle, placements.last()));
    }

    placements
}

fn is_near(outline: &[Point], middle: Point, placed: &[Point]) -> bool {
    outline.iter().zip(placed).all(|([x, y], [to_x, to_y])| {
        (x - middle[0] - to_x).powi(2) + (y - middle[1] - to_y).powi(2) <= BEND * BEND
    })
}

/// The first of the largest, as some of them are often alike.
fn widest_of(spreads: &[Matrix]) -> usize {
    let areas = spreads.iter().map(|spread| size_of(*spread)).enumerate();

    areas
        .fold(
            (0, f64::NEG_INFINITY),
            |best, (at, area)| if area > best.1 { (at, area) } else { best },
        )
        .0
}

/// Tells an outline as a shape that moves, turns, leans and stretches. Hardly
/// anything else happens to a bot, and it takes a fraction of the space.
pub(super) fn movement_of(outlines: &[Outline]) -> Movement {
    let middles: Vec<Point> = outlines.iter().map(|outline| middle_of(outline)).collect();
    let frames = || outlines.iter().zip(&middles);
    let spreads: Vec<Matrix> =
        frames().map(|(outline, middle)| spread_of(outline, *middle)).collect();
    let widest = widest_of(&spreads);
    let shape = carry(SAME, &outlines[widest], middles[widest]);
    let fits: Vec<Matrix> = frames()
        .map(|(outline, middle)| fit_of(&shape, spreads[widest], outline, *middle))
        .collect();
    let placements = placements_of(&fits, &middles);
    let is_rigid = frames()
        .zip(&fits)
        .all(|((outline, middle), fit)| is_near(outline, *middle, &carry(*fit, &shape, ORIGIN)));

    if is_rigid {
        return Movement { placements, shapes: vec![shape] };
    }

    let shapes = frames().zip(&fits).map(|((outline, middle), fit)| {
        if size_of(*fit) < TINY { shape.clone() } else { carry(inverse(*fit), outline, *middle) }
    });

    Movement { placements, shapes: shapes.collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEAN: [Point; 6] =
        [[-20.0, -10.0], [0.0, -14.0], [20.0, -10.0], [18.0, 10.0], [0.0, 6.0], [-20.0, 12.0]];

    fn place(turn: f64, grow: f64) -> Outline {
        let [sin, cos] = [turn.sin() * grow, turn.cos() * grow];

        carry([cos, sin, -sin, cos], &BEAN, ORIGIN)
    }

    fn bent() -> Outline {
        BEAN.iter().map(|[x, y]| [*x, y + x * x / 60.0]).collect()
    }

    fn turn_of(movement: &Movement, frame: usize) -> f64 {
        movement.placements[frame].turn - movement.placements[0].turn
    }

    #[track_caller]
    fn assert_near(value: f64, goal: f64) {
        assert!((value - goal).abs() < 1e-6, "{value} is not {goal}");
    }

    #[test]
    fn should_tell_a_stiff_outline_with_a_single_shape() {
        let movement = movement_of(&[place(0.0, 1.0), place(0.2, 1.1), place(0.4, 1.2)]);

        assert_eq!(movement.shapes.len(), 1);
        assert_near(turn_of(&movement, 1), 0.2);
        assert_near(turn_of(&movement, 2), 0.4);
    }

    #[test]
    fn should_take_the_first_of_the_shapes_that_are_as_large() {
        let over = BEAN.map(|[x, y]| [-x, -y]).to_vec();
        let movement = movement_of(&[place(0.0, 0.5), BEAN.to_vec(), over]);

        assert_near(movement.placements[1].turn, 0.0);
        assert_near(movement.placements[2].turn.abs(), TAU / 2.0);
    }

    #[test]
    fn should_follow_something_that_keeps_turning_the_same_way() {
        let outlines: Vec<Outline> =
            (0..13).map(|frame| place(f64::from(frame) / 6.0 * TAU, 1.0)).collect();

        assert_near(turn_of(&movement_of(&outlines), 12), TAU * 2.0);
    }

    #[test]
    fn should_change_the_shape_of_an_outline_that_bends() {
        let movement = movement_of(&[BEAN.to_vec(), bent(), BEAN.to_vec()]);

        assert_eq!((movement.shapes.len(), movement.placements.len()), (3, 3));
    }

    #[test]
    fn should_hide_something_without_turning_it() {
        let gone = vec![[3.0, 4.0]; 6];
        let movement = movement_of(&[place(0.5, 1.0), gone, place(0.5, 1.0)]);
        let Placement { spot, stretch, .. } = movement.placements[1];

        assert_eq!((movement.shapes.len(), spot, stretch), (1, [3.0, 4.0], [0.0, 0.0]));
        assert_near(turn_of(&movement, 1), 0.0);
    }

    #[test]
    fn should_have_a_shape_for_something_that_hides_and_bends() {
        let gone = vec![[3.0, 4.0]; 6];
        let Movement { shapes, .. } = movement_of(&[BEAN.to_vec(), gone, bent()]);

        assert_eq!(shapes.len(), 3);
        assert!(shapes[1].as_flattened().iter().all(|number| number.is_finite()));
    }
}
