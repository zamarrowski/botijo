//! Numbers as the web writes them: as short as they can be.

use std::fmt::Write;

const CENT: f64 = 100.0;
/// With more cents than this, a number could get digits that it does not have.
const MOST: i64 = 1_000_000_000_000_000;

fn write_digits(text: &mut String, number: u64) {
    if number > 9 {
        write_digits(text, number / 10);
    }

    text.push(char::from(b'0' + (number % 10) as u8));
}

/// Writes a number without decimals.
pub(super) fn write_whole(text: &mut String, number: i64) {
    if number < 0 {
        text.push('-');
    }

    write_digits(text, number.unsigned_abs());
}

/// Writes a number that comes in hundredths, such as -150 for `-1.5`.
pub(super) fn write_cents(text: &mut String, cents: i64) {
    if cents < 0 {
        text.push('-');
    }

    let size = cents.unsigned_abs();
    let [tenth, cent] = [size / 10 % 10, size % 10];

    write_digits(text, size / 100);

    if tenth + cent > 0 {
        text.push('.');
        write_digits(text, tenth);
    }

    if cent > 0 {
        write_digits(text, cent);
    }
}

/// Writes a number as the web does, where there is no such thing as `-0`. Almost
/// all of them have two decimals at most, and those are many times faster.
pub(crate) fn write_number(text: &mut String, value: f64) {
    let cents = (value * CENT + 0.5_f64.copysign(value)) as i64;

    if (-MOST..MOST).contains(&cents) && cents as f64 / CENT == value {
        write_cents(text, cents);
    } else {
        // Writing to a text never fails.
        let _ = write!(text, "{value}");
    }
}

pub(crate) fn print(value: f64) -> String {
    let mut text = String::new();

    write_number(&mut text, value);
    text
}

/// A number that not even needs a zero before its decimals.
pub(super) fn sharp(value: f64) -> String {
    let text = print(value);

    if value.abs() < 1.0 { text.replacen("0.", ".", 1) } else { text }
}

/// Three decimals at most. Halves go away from zero, as on the web.
pub(super) fn fine(value: f64) -> String {
    // Only odd sixteenths are halfway, and they would go to the even side.
    let is_halfway = (value * 16.0).abs() % 2.0 == 1.0;
    let text = format!("{:.3}", if is_halfway { value * (1.0 + f64::EPSILON) } else { value });
    let text = text.trim_end_matches('0').trim_end_matches('.');

    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_write_hundredths_as_any_other_number() {
        for cents in -25_000..25_000 {
            let value = f64::from(cents) / 100.0;

            assert_eq!(print(value), if cents == 0 { "0".into() } else { value.to_string() });
        }
    }

    #[test]
    fn should_keep_every_digit_of_a_number_that_has_more() {
        let values =
            [0.174, -1.943, 1e-9, 0.1 + 0.2, 1e15 + 0.5, -92_233_720_368_547_758.07, 1e300];

        for value in values {
            assert_eq!(print(value), value.to_string());
        }
    }

    #[test]
    fn should_write_numbers_that_cannot_be_drawn() {
        assert_eq!([f64::NAN, f64::NEG_INFINITY, -0.0].map(print), ["NaN", "-inf", "0"]);
    }

    #[test]
    fn should_leave_out_zeros_that_say_nothing() {
        assert_eq!([0.5, -0.48, 1.25, 0.0, -3.0].map(sharp), [".5", "-.48", "1.25", "0", "-3"]);
        assert_eq!([0.1, 53.0, 1.3, -0.0004].map(fine), ["0.1", "53", "1.3", "0"]);
    }

    #[test]
    fn should_round_halves_away_from_zero() {
        assert_eq!(
            [0.0625, -2.0625, 0.1875, 12.4375, 2.0005].map(fine),
            ["0.063", "-2.063", "0.188", "12.438", "2.001"]
        );
    }
}
