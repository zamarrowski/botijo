use std::{
    borrow::Cow,
    f64::consts::PI,
    fmt,
    sync::{Arc, LazyLock},
};

use super::{
    gestures::{Gesture, GestureSpec, cheer, is_same, poke, put, shine},
    life::{babble, ease, noise, pace, trace, wave, wave_from},
    pose::{Channel, Pose},
};
use crate::{
    core::{
        color::Rgb,
        geometry::{TAU, lerp},
        traits::Eyes,
    },
    names::named,
    render::{badge::Badge, glyphs::Glyph},
};

named! {
    /// Every built-in state: what a bot is doing until you say otherwise.
    pub enum State ("state") {
        /// Nothing in particular. Looks around now and then.
        Idle = "idle",
        /// Pays attention, more the louder the `level`.
        Listening = "listening",
        /// Turns something over.
        Thinking = "thinking",
        /// Goes over lines of text.
        Reading = "reading",
        /// Looks here and there for something.
        Searching = "searching",
        /// Rolls on and on with half-closed eyes.
        Working = "working",
        /// Types away, line after line.
        Writing = "writing",
        /// Talks, along with the `level` if there is one.
        Speaking = "speaking",
        /// Your turn.
        Waiting = "waiting",
        /// Tilts its head and frowns.
        Confused = "confused",
        /// It worked.
        Success = "success",
        /// It did not.
        Error = "error",
        /// Something may be wrong.
        Warning = "warning",
        /// Fast asleep.
        Sleeping = "sleeping",
        /// Switched off.
        Offline = "offline",
        /// Smiles with its eyes.
        Happy = "happy",
        /// Cannot stop jumping.
        Excited = "excited",
        /// Laughs out loud.
        Laughing = "laughing",
        /// Hearts for eyes.
        Love = "love",
        /// Blushes and looks away.
        Shy = "shy",
        /// Droops.
        Sad = "sad",
        /// Trembles.
        Scared = "scared",
        /// Wide-eyed.
        Surprised = "surprised",
        /// Red with anger.
        Angry = "angry",
        /// Its eyes go round.
        Dizzy = "dizzy",
    }
}

impl State {
    /// What it does. Start from it to make one of your own.
    pub fn spec(self) -> &'static Arc<StateSpec> {
        static SPECS: LazyLock<Vec<Arc<StateSpec>>> =
            LazyLock::new(|| State::ALL.iter().map(|state| Arc::new(recipe_of(*state))).collect());

        &SPECS[self as usize]
    }
}

impl From<State> for StateSpec {
    fn from(state: State) -> Self {
        Self::clone(state.spec())
    }
}

impl From<State> for Arc<StateSpec> {
    fn from(state: State) -> Self {
        Self::clone(state.spec())
    }
}

/// What a state knows when it moves a bot.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Beat {
    /// Seconds the bot has been alive.
    pub time: f64,
    /// Seconds since the state began.
    pub since: f64,
    /// From 0 to 1, different for each name. Keeps bots out of sync.
    pub phase: f64,
    /// How loud it is around the bot, if it was told.
    pub level: Option<f64>,
    /// How many times the body looks the same in one full roll.
    pub sides: u32,
}

/// What a state turns the eyes into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StateEyes {
    /// Another pair of eyes.
    Eyes(Eyes),
    /// Something else.
    Glyph(Glyph),
}

impl From<Eyes> for StateEyes {
    fn from(eyes: Eyes) -> Self {
        Self::Eyes(eyes)
    }
}

impl From<Glyph> for StateEyes {
    fn from(glyph: Glyph) -> Self {
        Self::Glyph(glyph)
    }
}

/// Receives the pose the bot is heading to and changes it in place.
type Motion = Arc<dyn Fn(&mut Pose, &Beat) + Send + Sync>;

/// A state of your own. Start from a built-in one or from scratch, and give it
/// to [`Options::state`](crate::Options::state). It is worth it to keep it in
/// an [`Arc`], so it is only built once.
///
/// ```
/// use botijo::{Channel, Options, Rgb, State, StateSpec};
///
/// let focused = StateSpec::from(State::Working)
///     .named("focused")
///     .tint(Rgb::hex(0x7c5cff), 0.4)
///     .pose([(Channel::Open, 0.4), (Channel::Tilt, -4.0)]);
///
/// let bot = Options::new("ada").state(focused);
/// # let _ = bot;
/// ```
#[derive(Clone)]
#[non_exhaustive]
pub struct StateSpec {
    /// How it is called. That of a built-in one is that of its [`State`].
    pub name: Cow<'static, str>,
    /// Channels that differ from the resting pose.
    pub pose: Vec<(Channel, f64)>,
    /// Movement on top of the pose. Runs once per frame.
    pub motion: Option<Motion>,
    /// Turns the eyes into something else, or into another pair of eyes.
    pub eyes: Option<StateEyes>,
    /// Corner sign, which the badge of the options can change.
    pub badge: Option<Badge>,
    /// A colour that washes over the body, and how much, from 0 to 1.
    pub tint: Option<(Rgb, f64)>,
    /// Gesture performed when the state begins.
    pub enter: Option<Arc<GestureSpec>>,
    /// Gesture repeated while the state lasts, and every how many seconds.
    pub every: Option<(Arc<GestureSpec>, f64)>,
    /// Depth and period, in seconds, of the breathing.
    pub breath: Option<[f64; 2]>,
    /// Second of the motion that best sums it up. Shown when it cannot move.
    pub still: f64,
    /// Whether the bot blinks.
    pub blinks: bool,
    /// Whether the bot looks around by itself.
    pub glances: bool,
    /// Whether the bot pays attention to the pointer.
    pub follows: bool,
}

impl StateSpec {
    /// A state where nothing happens yet, except for breathing and blinking.
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            pose: Vec::new(),
            motion: None,
            eyes: None,
            badge: None,
            tint: None,
            enter: None,
            every: None,
            breath: None,
            still: 0.0,
            blinks: true,
            glances: false,
            follows: true,
        }
    }

    /// Calls it something else.
    pub fn named(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Channels that differ from the resting pose. The rest stay as they were.
    pub fn pose(mut self, channels: impl IntoIterator<Item = (Channel, f64)>) -> Self {
        for (channel, value) in channels {
            put(&mut self.pose, channel, value);
        }

        self
    }

    /// Movement on top of the pose, instead of the one it had. It receives the
    /// pose that the bot is heading to, once per frame, and changes it in
    /// place.
    pub fn motion(mut self, motion: impl Fn(&mut Pose, &Beat) + Send + Sync + 'static) -> Self {
        self.motion = Some(Arc::new(motion));
        self
    }

    /// Turns the eyes into a [`Glyph`] or into another pair of [`Eyes`].
    pub fn eyes(mut self, eyes: impl Into<StateEyes>) -> Self {
        self.eyes = Some(eyes.into());
        self
    }

    /// Corner sign, which the badge of the options can change.
    pub fn badge(mut self, badge: Badge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// A colour that washes over the body, and how much, from 0 to 1.
    pub fn tint(mut self, color: impl Into<Rgb>, amount: f64) -> Self {
        self.tint = Some((color.into(), amount));
        self
    }

    /// Gesture performed when the state begins, built in or your own.
    pub fn enter(mut self, gesture: impl Into<Arc<GestureSpec>>) -> Self {
        self.enter = Some(gesture.into());
        self
    }

    /// Gesture repeated while the state lasts, every so many seconds.
    pub fn every(mut self, gesture: impl Into<Arc<GestureSpec>>, seconds: f64) -> Self {
        self.every = Some((gesture.into(), seconds));
        self
    }

    /// Depth and period, in seconds, of the breathing. `0.014` and `3.4` are
    /// those of most states.
    pub fn breath(mut self, depth: f64, period: f64) -> Self {
        self.breath = Some([depth, period]);
        self
    }

    /// Second of the motion that best sums it up. Shown when it cannot move.
    pub fn still(mut self, time: f64) -> Self {
        self.still = time;
        self
    }

    /// Whether the bot blinks. It does unless you say otherwise.
    pub fn blinks(mut self, blinks: bool) -> Self {
        self.blinks = blinks;
        self
    }

    /// Whether the bot looks around by itself. It does not unless you say so.
    pub fn glances(mut self, glances: bool) -> Self {
        self.glances = glances;
        self
    }

    /// Whether the bot pays attention to the pointer. It does unless you say
    /// otherwise.
    pub fn follows(mut self, follows: bool) -> Self {
        self.follows = follows;
        self
    }

    /// The gestures it performs, and the second when it first does.
    fn gestures(&self) -> [Option<(&GestureSpec, f64)>; 2] {
        let enter = self.enter.as_deref().map(|gesture| (gesture, 0.0));
        let every = self.every.as_ref().map(|(gesture, seconds)| (&**gesture, *seconds));

        [enter, every]
    }

    /// Whether both are the same state, however each of them moves: a motion
    /// written again on every frame is still the same one.
    pub(crate) fn is_like(&self, other: &Self) -> bool {
        self.name == other.name
            && self.pose == other.pose
            && self.eyes == other.eyes
            && self.badge == other.badge
            && self.tint == other.tint
            && self
                .gestures()
                .iter()
                .zip(other.gestures())
                .all(|(one, other)| is_alike(*one, other))
            && self.breath == other.breath
            && self.still == other.still
            && (self.blinks, self.glances, self.follows)
                == (other.blinks, other.glances, other.follows)
    }
}

/// Whether both are the same gesture at the same time, or there is none.
fn is_alike(one: Option<(&GestureSpec, f64)>, other: Option<(&GestureSpec, f64)>) -> bool {
    match (one, other) {
        (Some((one, before)), Some((other, now))) => before == now && one.is_like(other),
        (None, None) => true,
        _ => false,
    }
}

impl PartialEq for StateSpec {
    fn eq(&self, other: &Self) -> bool {
        self.is_like(other)
            && is_same(self.motion.as_ref(), other.motion.as_ref())
            && self.enter == other.enter
            && self.every == other.every
    }
}

impl fmt::Debug for StateSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StateSpec")
            .field("name", &self.name)
            .field("pose", &self.pose)
            .field("motion", &self.motion.as_ref().map(|_| "…"))
            .field("eyes", &self.eyes)
            .field("badge", &self.badge)
            .field("tint", &self.tint)
            .field("enter", &self.enter)
            .field("every", &self.every)
            .field("breath", &self.breath)
            .field("still", &self.still)
            .field("blinks", &self.blinks)
            .field("glances", &self.glances)
            .field("follows", &self.follows)
            .finish()
    }
}

/// How a body crouches and rises when it turns to something else.
const PERK: [f64; 4] = [0.12, -0.08, -0.03, 0.0];

fn side_of(step: f64) -> f64 {
    if step % 2.0 == 0.0 { -1.0 } else { 1.0 }
}

/// Seconds it takes a working bot to roll onto the next side.
pub(crate) const ROLL_STEP: f64 = 0.7;

fn recipe_of(state: State) -> StateSpec {
    let spec = StateSpec::new(state.name());

    match state {
        State::Idle | State::Listening | State::Speaking | State::Waiting | State::Confused => {
            company(state, spec)
        }
        State::Thinking | State::Reading | State::Searching | State::Working | State::Writing => {
            work(state, spec)
        }
        State::Success | State::Error | State::Warning | State::Sleeping | State::Offline => {
            outcome(state, spec)
        }
        State::Happy
        | State::Excited
        | State::Laughing
        | State::Love
        | State::Shy
        | State::Surprised => delight(state, spec),
        State::Sad | State::Scared | State::Angry | State::Dizzy => trouble(state, spec),
    }
}

/// What a bot does with somebody in front of it.
fn company(state: State, spec: StateSpec) -> StateSpec {
    match state {
        State::Listening => spec
            .still(0.3)
            .pose([(Channel::Grow, 1.12), (Channel::Tilt, 6.0), (Channel::Pitch, 0.06)])
            .motion(|pose, beat| {
                let level = beat.level.unwrap_or_else(|| 0.4 + wave(beat.time, 1.3) * 0.25);

                pose.puff += level * 0.05;
                pose.ripple += 0.15 + level * 0.9;
                pose.glow = 0.1 + level * 0.5;
                pose.tilt += wave(beat.time, 3.6) * 2.0;
            }),
        State::Speaking => spec.still(0.52).motion(|pose, beat| {
            let level = beat.level.unwrap_or_else(|| babble(beat.time));

            pose.squash += 0.05 - level * 0.19;
            pose.float -= level * 2.4;
            pose.ripple += level * 0.35;
            pose.glow = level * 0.3;
            pose.pitch += level * 0.05;
            pose.yaw = wave(beat.time, 5.3) * 0.17;
            pose.tilt = wave(beat.time, 3.1) * 3.4;
        }),
        State::Waiting => spec
            .enter(Gesture::Hop)
            .every(Gesture::Hop, 2.7)
            .still(0.5)
            .pose([(Channel::Grow, 1.18), (Channel::Pitch, 0.04)])
            .motion(|pose, beat| pose.tilt = (wave(beat.time, 3.4) * 4.0).tanh() * 8.0),
        State::Confused => spec
            .still(1.0)
            .pose([(Channel::Grow, 1.14), (Channel::Pitch, 0.14)])
            .motion(|pose, beat| {
                let [step, along] = pace(beat.since, 2.0);
                let side = side_of(step);

                pose.tilt = side * 13.0;
                pose.wink = side * 0.5;
                pose.squash += trace(&PERK, along);
            }),
        _ => spec.glances(true).motion(|pose, beat| pose.tilt += wave(beat.time, 7.2) * 1.4),
    }
}

fn roll(pose: &mut Pose, beat: &Beat) {
    let step = (beat.since / ROLL_STEP).floor();
    let progress = beat.since / ROLL_STEP - step;
    let push = (ease(progress * 2.4) * PI).sin();

    pose.yaw = wave(beat.time, 4.0 * ROLL_STEP) * 0.14;
    pose.squash += push * 0.07;
    pose.float -= push * 1.6;

    if beat.sides > 1 {
        pose.roll = ((step + ease(progress * 2.0)) * TAU) / f64::from(beat.sides);

        return;
    }

    let side = side_of(step);

    pose.tilt = side * 8.0;
    pose.x = side * 1.6;
}

fn type_away(pose: &mut Pose, beat: &Beat) {
    let [key, along] = pace(beat.since, 0.22);
    let column = key % 13.0;
    let is_back = column > 10.0;

    pose.x = if is_back { -8.0 } else { column * 1.7 - 8.0 };
    pose.yaw = pose.x * 0.04;
    pose.tilt = if is_back { -8.0 } else { 4.0 };
    pose.squash += noise(key, beat.phase) * 0.27 * (1.0 - ease(along * 2.0));
}

/// What a bot does while you wait.
fn work(state: State, spec: StateSpec) -> StateSpec {
    let spec = spec.follows(false);

    match state {
        State::Reading => spec
            .still(3.65)
            .pose([(Channel::Open, 0.8), (Channel::Grow, 1.14)])
            .motion(|pose, beat| {
                let [line, along] = pace(beat.since, 1.5);
                let end = 0.2 + noise(line, beat.phase) * 0.35;

                pose.yaw = lerp(-0.5, end, (along * 5.0).floor() / 4.0);
                pose.pitch = 0.04 - (line % 3.0) * 0.15;
                pose.tilt = pose.yaw * 9.0;
                pose.x = pose.yaw * 5.0;
            }),
        State::Searching => spec.still(0.6).pose([(Channel::Grow, 1.2)]).motion(|pose, beat| {
            let [step, along] = pace(beat.since, 1.1);
            let side = side_of(step);

            pose.yaw = side * (0.34 + noise(step, beat.phase) * 0.26);
            pose.pitch = noise(step + 0.5, beat.phase) * 0.8 - 0.42;
            pose.x = side * 5.0;
            pose.tilt = side * 8.0;
            pose.squash += trace(&PERK, along);
        }),
        State::Working => spec
            .still(0.35)
            .pose([
                (Channel::Open, 0.54),
                (Channel::Wide, 1.16),
                (Channel::Grow, 1.1),
                (Channel::Pitch, -0.08),
            ])
            .motion(roll),
        State::Writing => spec
            .still(1.3)
            .pose([
                (Channel::Puff, 0.92),
                (Channel::Open, 0.7),
                (Channel::Grow, 1.1),
                (Channel::Pitch, -0.24),
            ])
            .motion(type_away),
        _ => spec
            .still(1.1)
            .pose([(Channel::Melt, 0.42), (Channel::Ripple, 0.95), (Channel::Pitch, 0.3)])
            .motion(|pose, beat| {
                let side = (wave_from(beat.time, 5.2, 0.12) * 5.0).tanh();

                pose.yaw = side * 0.36;
                pose.tilt = side * -5.0 + wave(beat.time, 2.6) * 1.2;
                pose.glow = 0.24 + wave(beat.time, 1.7) * 0.2;
            }),
    }
}

/// How a bot is once it is done.
fn outcome(state: State, spec: StateSpec) -> StateSpec {
    match state {
        State::Success => {
            spec.enter(cheer()).every(shine(), 2.9).still(0.36).pose([(Channel::Arc, 1.0)]).motion(
                |pose, beat| {
                    let bounce = wave(beat.time, 1.3).abs();

                    pose.float -= bounce * 3.4;
                    pose.squash += (0.45 - bounce) * 0.06;
                    pose.tilt = wave(beat.time, 2.6) * 4.0;
                },
            )
        }
        State::Error => spec
            .enter(Gesture::Shake)
            .eyes(Glyph::Cross)
            .blinks(false)
            .still(0.55)
            .pose([(Channel::Sag, 0.7), (Channel::Tilt, -7.0)])
            .motion(|pose, beat| {
                if noise((beat.time * 3.2).floor(), beat.phase) > 0.76 {
                    pose.x += wave(beat.time, 0.07) * 1.7;
                    pose.tilt += wave(beat.time, 0.09) * 2.4;
                }
            }),
        State::Warning => spec
            .enter(Gesture::Shake)
            .still(0.4)
            .pose([(Channel::Slant, -0.52), (Channel::Grow, 1.12), (Channel::Open, 0.94)])
            .motion(|pose, beat| {
                let check = wave(beat.time, 3.2);

                pose.yaw = check * 0.32;
                pose.tilt = check * -6.0;
                pose.glow = 0.2 + wave(beat.time, 0.8) * 0.18;
            }),
        State::Sleeping => spec
            .follows(false)
            .blinks(false)
            .breath(0.045, 4.6)
            .still(1.15)
            .pose([
                (Channel::Arc, -1.0),
                (Channel::Sag, 1.0),
                (Channel::Squash, 0.05),
                (Channel::Tilt, 7.0),
                (Channel::Pitch, -0.12),
            ])
            .motion(|pose, beat| pose.tilt += wave(beat.time, 9.2) * 1.6),
        _ => {
            spec.blinks(false).follows(false).breath(0.0, 1.0).tint(Rgb::hex(0x8b_909c), 0.94).pose(
                [
                    (Channel::Open, 0.0),
                    (Channel::Wide, 1.2),
                    (Channel::Sag, 0.6),
                    (Channel::Squash, 0.03),
                    (Channel::Pitch, -0.12),
                    (Channel::Glint, 0.0),
                ],
            )
        }
    }
}

fn blush(pose: &mut Pose, beat: &Beat) {
    let [step, along] = pace(beat.since, 4.0);
    let side = side_of(step);
    let away = trace(&[1.0, 1.0, 1.0, 1.0, 0.1, 0.0, 1.0, 1.0, 1.0], along);
    let hide = trace(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0], along);

    pose.yaw = side * 0.42 * away;
    pose.pitch = 0.08 - away * 0.3;
    pose.tilt = (side * 9.0 + wave(beat.since, 1.0) * 4.0) * away;
    pose.grow = 1.3 - away * 0.2;
    pose.squash += hide * 0.16;
    pose.open = 1.0 - hide;
}

fn delight(state: State, spec: StateSpec) -> StateSpec {
    match state {
        State::Excited => spec
            .enter(cheer())
            .every(Gesture::Spin, 5.0)
            .eyes(Glyph::Star)
            .blinks(false)
            .still(0.2)
            .motion(|pose, beat| {
                let [step, along] = pace(beat.time, 0.42);
                let leap = (along * PI).sin() * (0.6 + noise(step, beat.phase) * 0.5);

                pose.float -= leap * 9.0;
                pose.squash += 0.1 - leap * 0.2;
                pose.tilt = side_of(step) * 7.0;
                pose.grow = 1.1 + leap * 0.2;
            }),
        State::Laughing => {
            spec.eyes(Glyph::Chevron).blinks(false).still(0.7).motion(|pose, beat| {
                let [_, along] = pace(beat.time, 3.0);
                let force = trace(&[0.2, 1.0, 1.0, 1.0, 0.8, 0.6, 0.2], along);
                let ha = wave(beat.time, 0.23) * force;

                pose.squash += ha * 0.22;
                pose.float -= (1.0 + ha) * 5.0 * force;
                pose.tilt = trace(&[4.0, -8.0, -8.0, 6.0, 7.0, 4.0, 4.0], along);
                pose.pitch = pose.tilt * -0.03;
            })
        }
        State::Love => spec.enter(Gesture::Hop).eyes(Glyph::Heart).blinks(false).still(0.2).motion(
            |pose, beat| {
                let thump = wave(beat.time, 0.86).max(0.0).powi(3);

                pose.grow = 1.12 + thump * 0.2;
                pose.puff += thump * 0.035;
                pose.glow = thump * 0.35;
                pose.tilt = wave(beat.time, 3.4) * 6.0;
            },
        ),
        State::Shy => spec
            .follows(false)
            .tint(Rgb::hex(0xff_7f9f), 0.8)
            .still(0.4)
            .pose([(Channel::Puff, 0.93)])
            .motion(blush),
        State::Surprised => spec
            .enter(Gesture::Hop)
            .still(0.2)
            .pose([
                (Channel::Grow, 1.34),
                (Channel::Wide, 1.12),
                (Channel::Squash, -0.07),
                (Channel::Pitch, 0.05),
            ])
            .motion(|pose, beat| pose.x += wave(beat.time, 0.12) * 0.3),
        _ => {
            spec.enter(Gesture::Hop).still(0.3).pose([(Channel::Arc, 1.0)]).motion(|pose, beat| {
                pose.tilt = wave(beat.time, 1.5) * 6.0;
                pose.x = wave(beat.time, 1.5) * 1.8;
                pose.float -= wave(beat.time, 1.5).abs() * 2.4;
            })
        }
    }
}

fn trouble(state: State, spec: StateSpec) -> StateSpec {
    match state {
        State::Scared => spec
            .enter(Gesture::Gasp)
            .every(Gesture::Gasp, 3.1)
            .tint(Rgb::hex(0xe9_edf7), 0.6)
            .still(1.65)
            .pose([(Channel::Grow, 1.36), (Channel::Puff, 0.88), (Channel::Squash, 0.08)])
            .motion(|pose, beat| {
                let [step, _] = pace(beat.time, 0.8);

                pose.x += wave(beat.time, 0.11) * 18.0;
                pose.yaw = noise(step, beat.phase) * 1.1 - 0.55;
                pose.tilt = pose.yaw * -9.0;
            }),
        State::Angry => spec
            .enter(poke())
            .tint(Rgb::hex(0xf5_333f), 0.86)
            .still(0.3)
            .pose([
                (Channel::Slant, 1.0),
                (Channel::Open, 0.9),
                (Channel::Wide, 1.2),
                (Channel::Grow, 1.1),
                (Channel::Glint, 0.0),
            ])
            .motion(|pose, beat| {
                let huff = wave(beat.time, 1.1).max(0.0);

                pose.x += wave(beat.time, 0.085) * 0.6;
                pose.puff += huff * 0.045;
                pose.squash += huff * 0.03;
            }),
        State::Dizzy => spec
            .enter(Gesture::Spin)
            .eyes(Glyph::Swirl)
            .follows(false)
            .blinks(false)
            .still(0.35)
            .pose([(Channel::Ripple, 0.7)])
            .motion(|pose, beat| {
                pose.tilt = wave(beat.time, 2.4) * 9.0;
                pose.x = wave_from(beat.time, 2.4, 0.25) * 2.8;
                pose.yaw = wave(beat.time, 3.1) * 0.24;
            }),
        _ => spec
            .breath(0.024, 4.4)
            .still(0.7)
            .pose([
                (Channel::Slant, -0.95),
                (Channel::Grow, 1.12),
                (Channel::Pitch, -0.2),
                (Channel::Sag, 0.9),
                (Channel::Squash, 0.03),
                (Channel::Glint, 0.0),
            ])
            .motion(|pose, beat| {
                pose.tilt = wave(beat.time, 5.4) * 3.0;
                pose.yaw = wave(beat.time, 5.4) * 0.12;
            }),
    }
}
