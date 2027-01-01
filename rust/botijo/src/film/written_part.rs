use std::borrow::Cow;

use super::{
    part::Part,
    seam::close_loop,
    short::write_short,
    track::{Reel, Track},
    values::Values,
};
use crate::svg::nodes::{Attrs, Value, print, value_in};

const SLIP: f64 = 0.15;
/// How much lighter or darker something can be.
const FADE: f64 = 0.03;
/// Stitches are drawn in tenths, and there are too many to follow one.
const LOOSE: f64 = 8.0;

fn tolerance_of(attribute: &str) -> f64 {
    if attribute == "fill-opacity" { FADE } else { SLIP }
}

/// The same dots, too small to be seen.
fn fade_out(dots: &str) -> String {
    let mut arcs = dots.split('a');
    let mut text = arcs.next().unwrap_or_default().to_owned();

    for arc in arcs {
        let next = arc.find('M').unwrap_or(arc.len());

        text.push_str("a0 0 0 1 0 0 0");
        text.push_str(&arc[next..]);
    }

    text
}

/// What it says in each frame. What cannot be seen stays where it was.
fn texts_of<'a>(steps: &[&'a Attrs], attribute: &str) -> Vec<Cow<'a, str>> {
    let text_in = |attrs: &'a Attrs| -> Cow<'a, str> {
        let is_hidden = attribute != "fill-opacity"
            && value_in(attrs, "fill-opacity") == Some(&Value::Number(0.0));

        match value_in(attrs, attribute).filter(|_| !is_hidden) {
            Some(Value::Text(text)) => Cow::Borrowed(text),
            Some(Value::Number(number)) => print(*number).into(),
            _ => "".into(),
        }
    };
    let mut texts: Vec<Cow<str>> = steps.iter().map(|attrs| text_in(attrs)).collect();
    let mut shown = texts.iter().find(|text| !text.is_empty()).cloned().unwrap_or_default();

    for text in &mut texts {
        if !text.is_empty() {
            shown = text.clone();
        } else if attribute == "d" {
            shown = fade_out(&shown).into();
        }

        *text = shown.clone();
    }

    texts
}

/// An attribute that is a number, or text with numbers in it. Stitches are
/// written without decimals.
pub(super) fn written_part(
    steps: &[&Attrs],
    attribute: &'static str,
    reel: &Reel,
    is_stitch: bool,
) -> Part {
    let first = value_in(steps[0], attribute);

    if steps.iter().all(|attrs| value_in(attrs, attribute) == first) {
        return Part::still(
            first.map(|value| (attribute, value.clone())).into_iter().collect::<Vec<_>>(),
        );
    }

    let texts = texts_of(steps, attribute);
    let mut values: Vec<Values> = texts.iter().map(|text| Values::parse(text)).collect();
    let end = reel.times.len();
    let (frames, tail) = values.split_at_mut(end - 1);

    close_loop(frames, tail, Values::mix);
    values.truncate(end);

    let decimals = if is_stitch { 0 } else { 2 };
    let mut now = String::new();
    let kind = (attribute == "transform").then_some("translate");
    let tolerance = if is_stitch { LOOSE } else { tolerance_of(attribute) };

    values[0].write(&mut now, decimals);

    let track = Track { attribute, kind, frames: values.into(), tolerance };
    let write = |text: &mut String, value: &Values| {
        if kind.is_none() {
            value.write(text, decimals);

            return;
        }

        for (index, number) in value.numbers.iter().enumerate() {
            if index > 0 {
                text.push(' ');
            }

            write_short(text, *number, 2);
        }
    };
    let animations =
        if track.is_moving() { track.animation(reel, false, write) } else { String::new() };

    Part::new(attribute, now, animations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::nodes::attrs;

    fn part(attribute: &'static str, attrs_of: impl Fn(u32) -> Attrs) -> Part {
        let reel = Reel { seconds: 1.0, times: vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0] };
        let steps: Vec<Attrs> = (0..8).map(attrs_of).collect();

        written_part(&steps.iter().collect::<Vec<_>>(), attribute, &reel, false)
    }

    fn values_in(part: &Part) -> Vec<&str> {
        let (_, rest) = part.animations.split_once(" values=\"").expect("an animation");

        rest.split(['"', ';']).take_while(|value| !value.contains('>')).collect()
    }

    #[test]
    fn should_only_write_once_what_never_changes() {
        assert_eq!(part("r", |_| attrs!["r" => 3.0].into()), Part::still(attrs!["r" => 3.0]));
        assert_eq!(part("fill", |_| attrs!["r" => 3.0].into()), Part::default());
    }

    #[test]
    fn should_not_animate_a_change_nobody_would_see() {
        let flicker = |frame| attrs!["fill-opacity" => 0.5 + f64::from(frame % 2) * 0.001].into();

        assert_eq!(part("fill-opacity", flicker), Part::still(attrs!["fill-opacity" => ".5"]));
    }

    #[test]
    fn should_start_and_end_with_the_same_value() {
        let growing = part("rx", |frame| attrs!["rx" => 10.0 + f64::from(frame) * 3.0].into());
        let values = values_in(&growing);

        assert_eq!((values[0], values[values.len() - 1]), ("25", "25"));
    }

    #[test]
    fn should_write_a_move_the_way_animations_want_it() {
        let moving = part("transform", |frame| {
            attrs!["transform" => format!("translate({} 4)", frame * 9)].into()
        });

        assert_eq!(moving.attrs, attrs!["transform" => "translate(45 4)"]);
        assert!(moving.animations.contains("type=\"translate\""));
        assert_eq!(values_in(&moving)[0], "45 4");
    }

    #[test]
    fn should_keep_in_its_place_what_cannot_be_seen() {
        let leaving = part("cx", |frame| {
            let (opacity, x) = if frame > 3 { (0.0, 0.0) } else { (1.0, 50.0 + f64::from(frame)) };

            attrs!["fill-opacity" => opacity, "cx" => x].into()
        });

        for value in values_in(&leaving) {
            assert!(value.parse::<f64>().is_ok_and(|value| value >= 50.0), "{value}");
        }
    }

    #[test]
    fn should_shrink_the_sparks_of_eyes_that_are_shut() {
        let dots = "M40 40a3 3 0 1 0 6 0a3 3 0 1 0-6 0M9 9a1 1 0 1 0 2 0a1 1 0 1 0-2 0";
        let blinking = part("d", |frame| attrs!["d" => if frame == 4 { "" } else { dots }].into());

        assert!(
            values_in(&blinking)
                .contains(&"M40 40a0 0 0 1 0 0 0a0 0 0 1 0 0 0M9 9a0 0 0 1 0 0 0a0 0 0 1 0 0 0")
        );
    }
}
