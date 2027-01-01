use std::fmt::Write;

/// A place on the 100 × 100 canvas of a drawing, across and down.
pub type Point = [f64; 2];

pub(crate) const TAU: f64 = std::f64::consts::TAU;

/// Never panics, whatever the limits are. What is not a number is the lowest.
pub(crate) fn clamp(value: f64, min: f64, max: f64) -> f64 {
    min.max(value).min(max)
}

pub(crate) fn lerp(from: f64, to: f64, amount: f64) -> f64 {
    from + (to - from) * amount
}

pub(crate) fn mix_points(from: Point, to: Point, amount: f64) -> Point {
    [lerp(from[0], to[0], amount), lerp(from[1], to[1], amount)]
}

pub(crate) fn middle_of(from: Point, to: Point) -> Point {
    [f64::midpoint(from[0], to[0]), f64::midpoint(from[1], to[1])]
}

/// Halves go up, as on the web, also below zero.
pub(crate) fn whole(value: f64) -> f64 {
    let above = value.ceil();

    if above - 0.5 > value { above - 1.0 } else { above }
}

pub(crate) fn round(value: f64) -> f64 {
    whole(value * 100.0) / 100.0
}

/// Zero has no sign, unlike what [`f64::signum`] says.
pub(crate) fn sign(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value.signum() }
}

const LARGEST: f64 = 1e9;

/// Whether a number can be drawn. A single `NaN` would spoil the whole bot.
pub(crate) fn is_sound(value: f64) -> bool {
    value.abs() < LARGEST
}

/// Writes a number as the web does, where there is no such thing as `-0`.
pub(crate) fn write_number(text: &mut String, value: f64) {
    let _ = write!(text, "{}", if value == 0.0 { 0.0 } else { value });
}

fn write_point(text: &mut String, [x, y]: Point) {
    write_number(text, round(x));
    text.push(' ');
    write_number(text, round(y));
}

/// A closed outline as an SVG path. Each point bends the line between the
/// middles of its two sides.
pub(crate) fn blob(points: &[Point], close: &str) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return String::new() };
    let mut path = String::with_capacity(points.len() * 14);

    path.push('M');
    write_point(&mut path, middle_of(*last, *first));

    for (index, point) in points.iter().enumerate() {
        let next = points[(index + 1) % points.len()];

        if index == 0 {
            path.push('Q');
            write_point(&mut path, *point);
            path.push(' ');
        } else {
            path.push('T');
        }

        write_point(&mut path, middle_of(*point, next));
    }

    path.push_str(close);
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_round_halves_up_on_both_sides_of_zero() {
        assert_eq!(
            [whole(2.5), whole(-2.5), whole(-0.5), whole(0.499_999_999_999_999_94)],
            [3.0, -2.0, 0.0, 0.0]
        );
    }

    #[test]
    fn should_write_numbers_without_a_negative_zero() {
        let mut text = String::new();
        write_number(&mut text, -0.0);
        write_number(&mut text, -1.25);

        assert_eq!(text, "0-1.25");
    }
}
