use std::borrow::Cow;

use super::{
    keyframes::{Numbers, keyframes_of},
    short::{short, write_short},
};
use crate::svg::nodes::{attrs, tag};

/// When each frame of a loop is shown, from 0 to 1, and how long it lasts.
pub(super) struct Reel {
    pub(super) seconds: f64,
    pub(super) times: Vec<f64>,
}

/// An attribute that changes along a loop, and what it is worth in each frame.
pub(super) struct Track<'a, T: Clone> {
    pub(super) attribute: &'static str,
    /// Which transform it is, for an attribute that is made of them.
    pub(super) kind: Option<&'static str>,
    pub(super) frames: Cow<'a, [T]>,
    /// How far from its place something can be without anybody noticing.
    pub(super) tolerance: f64,
}

impl<T: Clone + Numbers> Track<'_, T> {
    /// Whether it goes anywhere at all.
    pub(super) fn is_moving(&self) -> bool {
        let first = self.frames[0].numbers();

        self.frames.iter().map(Numbers::numbers).any(|frame| {
            frame.len() != first.len()
                || frame.iter().zip(first).any(|(now, then)| (now - then).abs() > self.tolerance)
        })
    }

    /// Writes it as an animation that never ends. It replaces what the still
    /// drawing says, or goes on top of the transforms before it.
    pub(super) fn animation(
        &self,
        reel: &Reel,
        is_extra: bool,
        write: impl Fn(&mut String, &T),
    ) -> String {
        let keys = keyframes_of(&self.frames, &reel.times, self.tolerance);
        let [mut times, mut values] = [String::new(), String::new()];
        let name = if self.kind.is_some() { "animateTransform" } else { "animate" };

        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                times.push(';');
                values.push(';');
            }

            write_short(&mut times, reel.times[*key], 3);
            write(&mut values, &self.frames[*key]);
        }

        tag(
            name,
            &attrs![
                "attributeName" => self.attribute,
                "type" => self.kind,
                "additive" => is_extra.then_some("sum"),
                "dur" => format!("{}s", short(reel.seconds, 3)),
                "repeatCount" => "indefinite",
                "keyTimes" => times,
                "values" => values,
            ],
            "",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::geometry::Point;

    fn reel() -> Reel {
        Reel { seconds: 2.0, times: vec![0.0, 0.25, 0.5, 1.0] }
    }

    fn track(values: &[f64], kind: Option<&'static str>) -> Track<'static, Point> {
        let frames: Vec<Point> = values.iter().map(|value| [*value, 0.0]).collect();

        Track { attribute: "opacity", kind, frames: frames.into(), tolerance: 0.1 }
    }

    fn write(text: &mut String, [value, _]: &Point) {
        write_short(text, *value, 2);
    }

    #[test]
    fn should_know_what_stays_still() {
        let bent = [vec![[1.0; 2]], vec![[1.0; 2]; 2]];

        assert!(!track(&[1.0, 1.05, 0.95], None).is_moving());
        assert!(track(&[1.0, 1.0, 2.0], None).is_moving());
        assert!(
            Track { attribute: "d", kind: None, frames: (&bent[..]).into(), tolerance: 9.0 }
                .is_moving()
        );
    }

    #[test]
    fn should_write_an_animation_that_never_ends() {
        assert_eq!(
            track(&[0.0, 1.0, 0.0, 0.0], None).animation(&reel(), false, write),
            "<animate attributeName=\"opacity\" dur=\"2s\" repeatCount=\"indefinite\" \
             keyTimes=\"0;.25;.5;1\" values=\"0;1;0;0\"/>"
        );
    }

    #[test]
    fn should_put_a_transform_on_top_of_the_ones_before_it() {
        let turn = track(&[0.0, 1.0, 0.0, 0.0], Some("rotate"));

        assert!(
            turn.animation(&reel(), false, write).starts_with(
                "<animateTransform attributeName=\"opacity\" type=\"rotate\" dur=\"2s\""
            )
        );
        assert!(turn.animation(&reel(), true, write).contains("type=\"rotate\" additive=\"sum\""));
    }
}
