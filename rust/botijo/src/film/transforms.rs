use super::{
    movement::Placement,
    part::Part,
    short::write_short,
    track::{Reel, Track},
};
use crate::core::geometry::{Point, TAU};

/// One of the steps that take a shape to its place.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Translate,
    Rotate,
    Skew,
    Scale,
}

impl Step {
    const fn name(self) -> &'static str {
        match self {
            Self::Translate => "translate",
            Self::Rotate => "rotate",
            Self::Skew => "skewX",
            Self::Scale => "scale",
        }
    }

    /// How much it has to do. An angle is a single number.
    fn there(self, place: &Placement) -> Point {
        match self {
            Self::Translate => place.spot,
            Self::Rotate => [place.turn, 0.0],
            Self::Skew => [place.skew.atan(), 0.0],
            Self::Scale => place.stretch,
        }
    }

    /// What undoes it.
    fn back(self, place: &Placement) -> Point {
        let there = self.there(place);

        match self {
            Self::Scale => there.map(|side| if side == 0.0 { 1.0 } else { 1.0 / side }),
            _ => there.map(|amount| -amount),
        }
    }

    fn write(self, text: &mut String, [x, y]: Point) {
        let decimals = if self == Self::Scale { 3 } else { 2 };

        if matches!(self, Self::Rotate | Self::Skew) {
            write_short(text, x * 360.0 / TAU, decimals);
        } else {
            write_short(text, x, decimals);
            text.push(' ');
            write_short(text, y, decimals);
        }
    }
}

/// Which way a shape goes.
#[derive(Clone, Copy)]
pub(super) enum Way {
    /// To its place.
    There,
    /// Back from it, from the last step to the first.
    Back,
}

/// How much of a step something takes to be in its place.
type Amount = fn(Step, &Placement) -> Point;

impl Way {
    fn steps(self) -> [(Step, Amount); 4] {
        let steps = [Step::Translate, Step::Rotate, Step::Skew, Step::Scale];

        match self {
            Self::There => steps.map(|step| (step, Step::there as _)),
            Self::Back => {
                let [first, second, third, fourth] = steps;

                [fourth, third, second, first].map(|step| (step, Step::back as _))
            }
        }
    }
}

/// How something has to move.
pub(super) struct Trip<'a> {
    pub(super) way: Way,
    pub(super) placements: &'a [Placement],
    /// How far from its place each point can be.
    pub(super) slip: f64,
    /// How far the points are from the middle.
    pub(super) reach: f64,
}

/// Puts something where its placements say, without the steps it can skip.
pub(super) fn transform_part(attribute: &'static str, trip: &Trip, reel: &Reel) -> Part {
    let Trip { way, placements, slip, reach } = trip;
    let tracks: Vec<(Step, Track<Point>)> = way
        .steps()
        .into_iter()
        .map(|(step, amount_of)| {
            let frames = placements.iter().map(|place| amount_of(step, place)).collect::<Vec<_>>();
            let tolerance = if step == Step::Translate { *slip } else { slip / reach };

            (step, Track { attribute, kind: Some(step.name()), frames: frames.into(), tolerance })
        })
        .filter(|(step, track)| *step == Step::Translate || track.is_moving())
        .collect();
    let mut now = String::new();

    for (step, track) in &tracks {
        now.push_str(step.name());
        now.push('(');
        step.write(&mut now, track.frames[0]);
        now.push(')');
    }

    let animations = if tracks.iter().any(|(_, track)| track.is_moving()) {
        tracks
            .iter()
            .enumerate()
            .map(|(index, (step, track))| {
                track.animation(reel, index > 0, |text, amount| step.write(text, *amount))
            })
            .collect()
    } else {
        String::new()
    };

    Part::new(attribute, now, animations)
}
