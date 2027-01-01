use std::ops::Range;

use super::{
    keyframes::Numbers,
    short::{write_next, write_short},
};
use crate::core::geometry::lerp;

/// Text with numbers in it, which can be mixed with another.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Values<'a> {
    /// What goes around the numbers.
    text: &'a str,
    pub(super) numbers: Vec<f64>,
}

impl Numbers for Values<'_> {
    fn numbers(&self) -> &[f64] {
        &self.numbers
    }
}

/// How long the number at the start of a text is, if there is one.
fn length_of(text: &[u8]) -> Option<usize> {
    let digits = |from: usize| text[from..].iter().take_while(|byte| byte.is_ascii_digit()).count();
    let start = usize::from(text.starts_with(b"-"));
    let dot = start + digits(start);
    let decimals = if text.get(dot) == Some(&b'.') { digits(dot + 1) } else { 0 };
    let end = if decimals > 0 { dot + 1 + decimals } else { dot };

    (end > start).then_some(end)
}

/// Where each number of a text is.
fn places_in(text: &str) -> impl Iterator<Item = Range<usize>> {
    let mut at = 0;

    std::iter::from_fn(move || {
        while at < text.len() {
            let start = at;
            let length = length_of(&text.as_bytes()[start..]);

            at += length.unwrap_or(1);

            if length.is_some() {
                return Some(start..at);
            }
        }

        None
    })
}

impl<'a> Values<'a> {
    pub(super) fn parse(text: &'a str) -> Self {
        let numbers = places_in(text).map(|place| text[place].parse().unwrap_or_default());

        Self { text, numbers: numbers.collect() }
    }

    pub(super) fn write(&self, text: &mut String, decimals: u32) {
        let mut end = 0;

        for (place, number) in places_in(self.text).zip(&self.numbers) {
            let is_stuck = end > 0 && place.start == end;

            text.push_str(&self.text[end..place.start]);
            end = place.end;

            // Two numbers may have had nothing but a minus sign between them.
            if is_stuck {
                write_next(text, *number, decimals);
            } else {
                write_short(text, *number, decimals);
            }
        }

        text.push_str(&self.text[end..]);
    }

    /// Texts that have nothing in common do not mix: one comes after the other.
    pub(super) fn mix(&self, to: &Self, amount: f64) -> Self {
        if self.numbers.len() != to.numbers.len() {
            return if amount < 0.5 { self.clone() } else { to.clone() };
        }

        let pairs = self.numbers.iter().zip(&to.numbers);

        Self { text: to.text, numbers: pairs.map(|(from, to)| lerp(*from, *to, amount)).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn print(values: &Values) -> String {
        let mut text = String::new();

        values.write(&mut text, 2);
        text
    }

    fn mix(from: &str, to: &str, amount: f64) -> String {
        print(&Values::parse(from).mix(&Values::parse(to), amount))
    }

    #[test]
    fn should_put_a_text_back_together() {
        for text in ["translate(-4 .25)", "M1 2a3 3 0 1 0 6 0", "none", "", "12 - . é"] {
            assert_eq!(print(&Values::parse(text)), text);
        }
    }

    #[test]
    fn should_tell_every_number_apart() {
        assert_eq!(Values::parse("M1.5.25-3-.5 7.").numbers, [1.5, 0.25, -3.0, -0.5, 7.0]);
        assert_eq!(print(&Values::parse("M1.5.25-3-.5 7.")), "M1.5 .25-3-.5 7.");
    }

    #[test]
    fn should_mix_the_numbers_of_two_texts() {
        assert_eq!(mix("translate(0 10)", "translate(4 20)", 0.25), "translate(1 12.5)");
    }

    #[test]
    fn should_jump_between_texts_that_have_nothing_in_common() {
        assert_eq!(mix("1 2", "1 2 3", 0.4), "1 2");
        assert_eq!(mix("1 2", "1 2 3", 0.6), "1 2 3");
    }

    #[test]
    fn should_keep_two_numbers_apart_when_one_of_them_loses_its_sign() {
        assert_eq!(mix("M5 4", "M5-2", 0.25), "M5 2.5");
        assert_eq!(mix("M5 4", "M5-2", 0.75), "M5-.5");
    }
}
