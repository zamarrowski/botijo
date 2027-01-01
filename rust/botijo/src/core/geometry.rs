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

/// A number that can be drawn. It is zero if this one cannot.
pub(crate) fn sound(value: f64) -> f64 {
    if is_sound(value) { value } else { 0.0 }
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
}
