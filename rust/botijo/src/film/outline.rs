use super::short::{write_next, write_short};
use crate::core::geometry::{Point, middle_of, mix_points, whole};

/// The points of an edge. An outline that is hidden has none.
pub(super) type Outline = Vec<Point>;

pub(super) fn mix_outlines(from: &Outline, to: &Outline, amount: f64) -> Outline {
    from.iter().zip(to).map(|(from, to)| mix_points(*from, *to, amount)).collect()
}

/// The same outline, starting from another of its points.
pub(super) fn read_from(outline: &[Point], start: usize) -> Outline {
    [&outline[start..], &outline[..start]].concat()
}

const CENT: f64 = 100.0;

/// A step of a curve, which only has a command if it is not the last one again.
fn write_step(path: &mut String, command: Option<char>, step: Point) {
    let [x, y] = step.map(|cents| cents / CENT);

    if let Some(command) = command {
        path.push(command);
        write_short(path, x, 2);
    } else {
        write_next(path, x, 2);
    }

    write_next(path, y, 2);
}

/// Writes the same curve as a still, but as steps from one point to the next,
/// which takes a third less.
pub(super) fn write_path(path: &mut String, outline: &[Point], close: &str) {
    let (Some(first), Some(last)) = (outline.first(), outline.last()) else { return };
    let step_to =
        |from: Point, [x, y]: Point| [whole(x * CENT) - from[0], whole(y * CENT) - from[1]];
    let mut at = step_to([0.0; 2], middle_of(*last, *first));

    write_step(path, Some('M'), at);
    write_step(path, Some('q'), step_to(at, *first));

    for (index, point) in outline.iter().enumerate() {
        let next = outline[(index + 1) % outline.len()];
        let step = step_to(at, middle_of(*point, next));

        write_step(path, (index == 1).then_some('t'), step);
        at = [at[0] + step[0], at[1] + step[1]];
    }

    path.push_str(close);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{core::geometry::TAU, film::player::stops_in, svg::path::write_outline};

    const SQUARE: [Point; 4] = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

    fn path_of(outline: &[Point]) -> String {
        let mut path = String::new();

        write_path(&mut path, outline, "z");
        path
    }

    /// Where the curves of an outline end, as they should be.
    fn stops_of(outline: &[Point]) -> Vec<Point> {
        let next = outline.iter().cycle().skip(1);
        let mut stops: Vec<Point> =
            outline.iter().zip(next).map(|(point, next)| middle_of(*point, *next)).collect();

        stops.rotate_right(1);
        stops.push(stops[0]);
        stops
    }

    #[test]
    fn should_mix_two_outlines_point_by_point() {
        let moved = SQUARE.map(|[x, y]| [x + 4.0, y]).to_vec();

        assert_eq!(mix_outlines(&SQUARE.to_vec(), &moved, 0.25)[2], [11.0, 10.0]);
    }

    #[test]
    fn should_read_an_outline_from_any_of_its_points() {
        assert_eq!(read_from(&SQUARE, 0), SQUARE);
        assert_eq!(read_from(&SQUARE, 1), [SQUARE[1], SQUARE[2], SQUARE[3], SQUARE[0]]);
    }

    #[test]
    fn should_write_steps_without_what_says_nothing() {
        assert_eq!(path_of(&SQUARE), "M0 5q0-5 5-5t5 5-5 5-5-5z");
        assert_eq!(path_of(&[]), "");
    }

    #[test]
    fn should_draw_the_same_curve_as_a_still_in_less_space() {
        let outline: Outline = (0..12)
            .map(|index| {
                let (sin, cos) = (f64::from(index) * TAU / 12.0 + 0.3).sin_cos();
                let radius = if index % 3 == 0 { 46.0 } else { 40.0 };

                [50.0 + cos * radius, 50.0 + sin * radius]
            })
            .collect();
        let path = path_of(&outline);
        let stops = stops_in(&path);
        let mut still = String::new();

        write_outline(&mut still, &outline, "Z");

        assert_eq!(stops.len(), 13);
        assert!(path.len() < still.len());

        for ([x, y], [right_x, right_y]) in stops.into_iter().zip(stops_of(&outline)) {
            assert!((x - right_x).hypot(y - right_y) < 0.02);
        }
    }
}
