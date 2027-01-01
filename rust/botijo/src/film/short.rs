use std::fmt::Write;

use crate::{core::geometry::whole, svg::numbers::write_number};

/// From here on a number is written as it is.
const LARGEST: f64 = 1e15;

/// Adds a number to a text in as few characters as possible. A film has
/// thousands of them, and this is many times faster than writing any number.
pub(super) fn write_short(text: &mut String, value: f64, decimals: u32) {
    let scale = 10_u64.pow(decimals);
    let steps = whole(value * scale as f64);

    if steps.is_nan() || steps.abs() >= LARGEST {
        write_number(text, steps / scale as f64);

        return;
    }

    if steps < 0.0 {
        text.push('-');
    }

    let steps = steps.abs() as u64;
    let [units, mut rest] = [steps / scale, steps % scale];

    // Writing to a text never fails.
    if units > 0 || rest == 0 {
        let _ = write!(text, "{units}");
    }

    if rest > 0 {
        let mut digits = decimals as usize;

        while rest % 10 == 0 {
            rest /= 10;
            digits -= 1;
        }

        let _ = write!(text, ".{rest:0digits$}");
    }
}

/// Adds a number right after another one. A minus sign is enough to tell them
/// apart.
pub(super) fn write_next(text: &mut String, value: f64, decimals: u32) {
    let start = text.len();

    write_short(text, value, decimals);

    if !text[start..].starts_with('-') {
        text.insert(start, ' ');
    }
}

pub(super) fn short(value: f64, decimals: u32) -> String {
    let mut text = String::new();

    write_short(&mut text, value, decimals);
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_leave_out_whatever_says_nothing() {
        let texts = [0.5, -0.5, 10.5, 3.0, -0.001, 0.0, -20.0].map(|value| short(value, 2));

        assert_eq!(texts, [".5", "-.5", "10.5", "3", "0", "0", "-20"]);
    }

    #[test]
    fn should_keep_as_many_decimals_as_it_is_asked_for() {
        assert_eq!([2, 3, 0].map(|decimals| short(1.23456, decimals)), ["1.23", "1.235", "1"]);
        assert_eq!([2, 3, 0].map(|decimals| short(-0.0504, decimals)), ["-.05", "-.05", "0"]);
    }

    #[test]
    fn should_round_halves_up_on_both_sides_of_zero() {
        assert_eq!([2.5, -2.5, 0.5, -0.5].map(|value| short(value, 0)), ["3", "-2", "1", "0"]);
    }

    #[test]
    fn should_write_every_number_as_it_is() {
        for units in (-250_000..250_000).step_by(7) {
            let value = f64::from(units) / 1000.0;

            assert_eq!(format!("0{}", short(value, 3).replace('-', "")).parse(), Ok(value.abs()));
        }

        assert_eq!(short(1e18, 2), "1000000000000000000");
        assert_eq!(short(f64::NAN, 2), "NaN");
    }
}
