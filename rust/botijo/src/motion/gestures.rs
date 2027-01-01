use std::{
    any::{Any, TypeId},
    fmt,
    sync::{Arc, LazyLock},
};

use super::pose::{Channel, Pose};
use crate::names::named;

named! {
    /// Every built-in gesture: something a bot does once, on top of its state.
    pub enum Gesture ("gesture") {
        /// A little jump.
        Hop = "hop",
        /// Yes.
        Nod = "nod",
        /// No.
        Shake = "shake",
        /// Closes one eye.
        Wink = "wink",
        /// Turns around, like a top.
        Spin = "spin",
        /// A somersault.
        Flip = "flip",
        /// Vanishes and comes back.
        Pop = "pop",
        /// Takes a sudden breath.
        Gasp = "gasp",
        /// Lets a long breath out.
        Sigh = "sigh",
    }
}

impl Gesture {
    /// What it does. Start from it to make one of your own.
    pub fn spec(self) -> &'static Arc<GestureSpec> {
        static SPECS: LazyLock<Vec<Arc<GestureSpec>>> = LazyLock::new(|| {
            Gesture::ALL.iter().map(|gesture| Arc::new(recipe_of(*gesture))).collect()
        });

        &SPECS[self as usize]
    }
}

impl From<Gesture> for GestureSpec {
    fn from(gesture: Gesture) -> Self {
        Self::clone(gesture.spec())
    }
}

impl From<Gesture> for Arc<GestureSpec> {
    fn from(gesture: Gesture) -> Self {
        Self::clone(gesture.spec())
    }
}

type Move = Arc<dyn Fn(&mut Pose, f64) + Send + Sync>;

/// A gesture of your own, to [`play`](crate::Bot::play) it or to give it to a
/// state. List the values each channel goes through: springs draw the curve
/// between them. It takes a second unless you say otherwise.
///
/// ```
/// use botijo::{Bot, Channel, GestureSpec, Options};
///
/// let moonwalk = GestureSpec::new(1.2)
///     .track(Channel::X, [0.0, -12.0, 12.0, 0.0])
///     .track(Channel::Tilt, [0.0, 8.0, -8.0, 0.0]);
///
/// Bot::new(Options::new("ada")).play(moonwalk);
/// ```
#[derive(Clone)]
#[non_exhaustive]
pub struct GestureSpec {
    /// Seconds it takes.
    pub seconds: f64,
    /// Values each channel goes through, evenly spread along the gesture, as
    /// if the bot were at rest. They add up with whatever it is doing. Repeat
    /// one to hold it.
    pub tracks: Vec<(Channel, Vec<f64>)>,
    /// Speed given to some channels at the start.
    pub kicks: Vec<(Channel, f64)>,
    /// Whole turns around itself, like a top.
    pub spins: i32,
    /// Whole somersaults.
    pub flips: i32,
    /// Whether a sweep of light crosses the body.
    pub gleams: bool,
    /// Changes the pose in place, for whatever a track cannot say.
    pub motion: Option<Move>,
    /// Which piece of code the motion is, however many times it is written.
    code: Option<TypeId>,
}

impl GestureSpec {
    /// A gesture that takes some seconds and does nothing yet.
    pub fn new(seconds: f64) -> Self {
        Self {
            seconds,
            tracks: Vec::new(),
            kicks: Vec::new(),
            spins: 0,
            flips: 0,
            gleams: false,
            motion: None,
            code: None,
        }
    }

    /// Seconds it takes.
    pub fn seconds(mut self, seconds: f64) -> Self {
        self.seconds = seconds;
        self
    }

    /// The values that a channel goes through, evenly spread along the
    /// gesture. End at rest, so that nothing is left. Two channels are not
    /// for a track: a jump is a [`kick`](Self::kick) to `Y`, and gravity does
    /// the rest, while `Sway` follows movement by itself.
    pub fn track(mut self, channel: Channel, values: impl IntoIterator<Item = f64>) -> Self {
        put(&mut self.tracks, channel, values.into_iter().collect());
        self
    }

    /// The speed that a channel gets at the start. `-112` for `Y` is a hop.
    pub fn kick(mut self, channel: Channel, speed: f64) -> Self {
        put(&mut self.kicks, channel, speed);
        self
    }

    /// Whole turns around itself, like a top. Below zero, the other way.
    pub fn spins(mut self, turns: i32) -> Self {
        self.spins = turns;
        self
    }

    /// Whole somersaults. Below zero, backwards.
    pub fn flips(mut self, turns: i32) -> Self {
        self.flips = turns;
        self
    }

    /// Whether a sweep of light crosses the body.
    pub fn gleams(mut self, gleams: bool) -> Self {
        self.gleams = gleams;
        self
    }

    /// Changes the pose in place, for whatever a track cannot say. It gets the
    /// seconds since the gesture began.
    pub fn motion(mut self, motion: impl Fn(&mut Pose, f64) + Send + Sync + 'static) -> Self {
        self.code = Some(motion.type_id());
        self.motion = Some(Arc::new(motion));
        self
    }

    /// Whether both are the same gesture, even if it was written again: an app
    /// that builds its options on every frame has a new motion each time.
    pub(crate) fn is_like(&self, other: &Self) -> bool {
        self.seconds == other.seconds
            && self.tracks == other.tracks
            && self.kicks == other.kicks
            && (self.spins, self.flips, self.gleams) == (other.spins, other.flips, other.gleams)
            && self.code == other.code
            // Nobody knows the code of one that was not given to `motion`.
            && (self.code.is_some() || is_same(self.motion.as_ref(), other.motion.as_ref()))
    }
}

/// Gives a channel a value, instead of the one it may have.
pub(crate) fn put<T>(list: &mut Vec<(Channel, T)>, channel: Channel, value: T) {
    match list.iter_mut().find(|(other, _)| *other == channel) {
        Some((_, old)) => *old = value,
        None => list.push((channel, value)),
    }
}

/// Whether both do the same, or neither does anything.
pub(crate) fn is_same<T: ?Sized>(one: Option<&Arc<T>>, other: Option<&Arc<T>>) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => Arc::ptr_eq(one, other),
        (None, None) => true,
        _ => false,
    }
}

impl PartialEq for GestureSpec {
    fn eq(&self, other: &Self) -> bool {
        self.is_like(other) && is_same(self.motion.as_ref(), other.motion.as_ref())
    }
}

impl fmt::Debug for GestureSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GestureSpec")
            .field("seconds", &self.seconds)
            .field("tracks", &self.tracks)
            .field("kicks", &self.kicks)
            .field("spins", &self.spins)
            .field("flips", &self.flips)
            .field("gleams", &self.gleams)
            .field("motion", &self.motion.as_ref().map(|_| "…"))
            .finish_non_exhaustive()
    }
}

/// Every track ends at rest, so nothing is left.
fn recipe_of(gesture: Gesture) -> GestureSpec {
    match gesture {
        Gesture::Hop => GestureSpec::new(0.5).kick(Channel::Y, -112.0).kick(Channel::Squash, -2.6),
        Gesture::Nod => GestureSpec::new(0.84)
            .track(Channel::Pitch, [0.0, -0.48, 0.0, 0.34, 0.0, -0.17, 0.0, 0.0, 0.0])
            .track(Channel::Squash, [0.0, 0.06, 0.0, -0.04, 0.0, 0.02, 0.0, 0.0, 0.0]),
        Gesture::Shake => GestureSpec::new(0.78)
            .track(
                Channel::Yaw,
                [0.0, 1.1, 0.0, -1.0, 0.0, 0.7, 0.0, -0.4, 0.0, 0.2, 0.0, 0.0, 0.0],
            )
            .track(Channel::X, [0.0, 6.0, 0.0, -5.0, 0.0, 4.0, 0.0, -2.0, 0.0, 1.0, 0.0, 0.0, 0.0]),
        Gesture::Wink => GestureSpec::new(0.6)
            .track(Channel::Wink, [1.0, 1.0, 1.0, 1.0, 0.0, 0.0])
            .track(Channel::Tilt, [6.0, 6.0, 6.0, 6.0, 0.0, 0.0]),
        Gesture::Spin => {
            GestureSpec::new(0.9).spins(1).track(Channel::Squash, [0.0, -0.04, -0.05, -0.04, 0.0])
        }
        Gesture::Flip => {
            GestureSpec::new(0.62).kick(Channel::Y, -168.0).kick(Channel::Squash, -3.2).flips(1)
        }
        Gesture::Pop => GestureSpec::new(0.8)
            .kick(Channel::Puff, -16.0)
            .track(Channel::Puff, [0.0, 0.0, 1.0, 1.0, 1.0])
            .track(Channel::Squash, [0.0, 0.0, -0.15, 0.1, 0.0]),
        Gesture::Gasp => GestureSpec::new(0.9)
            .track(Channel::Squash, [0.0, -0.25, -0.2, -0.15, 0.0, 0.0])
            .track(Channel::Grow, [1.0, 1.5, 1.5, 1.4, 1.0, 1.0]),
        Gesture::Sigh => GestureSpec::new(1.4)
            .track(Channel::Puff, [1.0, 1.1, 1.1, 0.95, 0.95, 1.0, 1.0])
            .track(Channel::Squash, [0.0, -0.1, -0.1, 0.1, 0.1, 0.1, 0.0])
            .track(Channel::Sag, [0.0, -0.3, -0.3, 1.2, 1.2, 1.0, 0.0])
            .track(Channel::Pitch, [0.0, 0.2, 0.2, -0.2, -0.2, -0.1, 0.0])
            .track(Channel::Open, [1.0, 1.0, 0.0, 0.0, 0.0, 0.5, 1.0]),
    }
}

// Parts of some states. On their own nobody would know what they mean, so they
// cannot be played by name.

pub(crate) fn cheer() -> GestureSpec {
    GestureSpec::new(1.1)
        .kick(Channel::Y, -134.0)
        .kick(Channel::Squash, -3.0)
        .spins(1)
        .gleams(true)
        .track(Channel::Arc, [1.0, 0.0])
}

pub(crate) fn shine() -> GestureSpec {
    GestureSpec::new(1.0).gleams(true)
}

pub(crate) fn poke() -> GestureSpec {
    GestureSpec::new(0.7)
        .kick(Channel::Squash, 3.6)
        .kick(Channel::Ripple, 6.0)
        .track(Channel::Open, [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0])
}

/// What a bot feels when it becomes someone else.
pub(crate) fn jolt() -> GestureSpec {
    GestureSpec::new(RECOIL).kick(Channel::Ripple, 7.0).kick(Channel::Squash, -1.75)
}

/// Seconds a gesture has to wait to be performed again.
pub(crate) const RECOIL: f64 = 0.1;
