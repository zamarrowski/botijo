use std::sync::Arc;

use crate::{
    core::{
        color::mix,
        geometry::{Point, clamp, sound},
        shapes::{Shape, mold_of},
        traits::{Traits, traits_of},
    },
    motion::{
        aim::aim,
        attention::{attend, attention_of},
        pose::Pose,
        states::{Beat, StateEyes, StateSpec},
    },
    options::{Options, Silhouette},
    render::{
        badge::pin_of,
        glyphs::Glyph,
        rig::{Figure, Rig},
        tones::{Paint, tones_of},
    },
};

/// A bot below this many pixels has fewer details.
const SMALL: f64 = 48.0;

/// How a bot looks, once its options have been worked out.
#[derive(Clone, Debug)]
pub(crate) struct Look {
    pub(crate) rig: Rig,
    pub(crate) state: Arc<StateSpec>,
    /// What the state turns the eyes into, if it does.
    pub(crate) glyph: Option<Glyph>,
    /// Whether it wears a body of its own. It is somebody else when this or
    /// its name change, but not while its body is being sculpted.
    is_own: bool,
    name: String,
}

fn traits_for(options: &Options) -> Traits {
    let traits = traits_of(&options.name);
    let own = options.eyes.unwrap_or(traits.eyes);
    let shape = match options.shape {
        Some(Silhouette::Shape(shape)) => shape,
        _ => traits.shape,
    };
    let eyes = match options.state.eyes {
        Some(StateEyes::Eyes(eyes)) => eyes,
        _ => own,
    };

    Traits { shape, eyes, ..traits }
}

fn paint_of(options: &Options, traits: &Traits) -> Paint {
    let own = options.color.unwrap_or_else(|| [traits.color.rgb(); 2]);

    match options.state.tint {
        Some((tint, amount)) => own.map(|color| mix(color, tint, clamp(amount, 0.0, 1.0))),
        None => own,
    }
}

impl Look {
    pub(crate) fn of(options: &Options) -> Self {
        let Options { state, finish, .. } = options;
        let traits = traits_for(options);
        let is_own = matches!(options.shape, Some(Silhouette::Mold(_)));
        let mold = options.shape.as_ref().map_or_else(|| mold_of(traits.shape), Silhouette::mold);
        let badge = options
            .badge
            .or(state.badge)
            .and_then(|kind| pin_of(kind, options.badge_corner, options.badge_color, *finish));

        Self {
            rig: Rig {
                figure: Figure { mold, gap: traits.gap },
                traits,
                tones: tones_of(paint_of(options, &traits), *finish),
                finish: *finish,
                badge: badge.map(Arc::new),
                shadow: options.shadow,
                small: options.size < SMALL,
            },
            state: Arc::clone(state),
            glyph: match state.eyes {
                Some(StateEyes::Glyph(glyph)) => Some(glyph),
                _ => None,
            },
            is_own,
            name: options.name.clone(),
        }
    }

    /// Changes when the bot becomes someone else, not while it is sculpted.
    pub(crate) fn identity(&self) -> (&str, Option<Shape>) {
        (&self.name, (!self.is_own).then_some(self.rig.traits.shape))
    }

    /// The second of its state that sums it up.
    pub(crate) fn still(&self) -> f64 {
        sound(self.state.still)
    }

    /// The pose of its state at a moment, without anything else that is going
    /// on.
    pub(crate) fn pose_at(&self, time: f64, level: Option<f64>, attention: Option<Point>) -> Pose {
        let traits = &self.rig.traits;
        let beat = Beat {
            time,
            since: time,
            phase: traits.phase,
            level,
            sides: self.rig.figure.mold.sides,
        };
        // Springs never leave a place that is not a number, so none starts there.
        let mut pose = aim(&self.state, traits, &beat).or(&Pose::REST);

        if let Some(attention) = attention {
            attend(&mut pose, attention, None);
        }

        pose
    }
}

/// How loud it is, if somebody says so.
pub(crate) fn level_of(options: &Options) -> Option<f64> {
    options.level.map(|level| if level.is_nan() { 0.0 } else { clamp(level, 0.0, 1.0) })
}

/// Where a bot of that size turns to look at a point, counted from its top
/// left corner.
pub(crate) fn attention_to(size: f64, [x, y]: Point) -> Option<Point> {
    attention_of(size, x - size / 2.0, y - size / 2.0)
}
