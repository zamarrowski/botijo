use std::{mem, sync::Arc};

use super::{
    acts::{Act, gleam_of, perform, turns_of},
    gaze::{Goal, blinking, chase_gaze, goal_of},
    skin::Skin,
    trail::Trail,
};
use crate::{
    core::geometry::{Point, TAU, clamp, is_sound, whole},
    drawing::{Drawing, Moment},
    look::{Look, attention_to, level_of},
    motion::{
        aim::aim,
        attention::{attend, leap_of},
        form::Form,
        gestures::{Gesture, GestureSpec, RECOIL, jolt},
        life::{blink_at, ease, glance_at, lid_at, noise},
        pose::{Channel, Pose},
        springs::{SAFE_STEP, integrate, is_calm},
        states::Beat,
    },
    options::{Animate, FASTEST, Options},
    render::{
        eyes::{Gaze, gaze_of},
        rig::Rig,
        tones::{Tones, mix_tones},
    },
};

const FADE: f64 = 0.5;
const GAZE_RATE: f64 = 26.0;
const LID_RATE: f64 = 70.0;
/// Closing the eyes less than this does not show.
const OPEN: f64 = 0.001;
const PAUSE: f64 = 2.0;
const DEGREES: f64 = 360.0;
const HIGH: f64 = -10.0;
const SWAY: f64 = 9.0;
/// Seconds that springs can go through at once and stay smooth.
const LONGEST_STEP: f64 = 0.05;
/// Seconds after which a bot was not being watched, rather than late.
const LONGEST_FRAME: f64 = 1.0;

/// Colours on their way to those of the options.
#[derive(Clone, Copy, Debug)]
struct Fade {
    from: Tones,
    progress: f64,
}

/// Everything that moves in a bot, and how fast it does.
#[derive(Clone, Debug)]
pub(crate) struct Posture {
    pub(crate) pose: Pose,
    speed: Pose,
    form: Form,
    gaze: Gaze,
    goal: Option<Goal>,
    pub(crate) lid: f64,
    /// Second of its life when its eyes last leapt to look elsewhere.
    leapt: f64,
    skin: Skin,
    trail: Trail,
    tones: Tones,
    fade: Option<Fade>,
    pub(crate) acts: Vec<Act>,
    /// Seconds the bot has been alive.
    pub(crate) time: f64,
    /// Seconds since the state began.
    pub(crate) since: f64,
}

impl Posture {
    /// The posture of the still drawing, where all movement starts.
    fn still(look: &Look, level: Option<f64>, attention: Option<Point>) -> Self {
        let time = look.still();
        let pose = look.pose_at(time, level, attention);
        let Rig { figure, traits, tones, .. } = &look.rig;

        Self {
            pose,
            speed: Pose::MOTIONLESS,
            form: Form::new(figure.clone()),
            gaze: gaze_of(traits.eyes, &pose, time, look.glyph),
            goal: None,
            lid: 0.0,
            leapt: f64::NEG_INFINITY,
            skin: Skin::SMOOTH,
            trail: Trail::settled(&pose, figure.mold.room),
            tones: *tones,
            fade: None,
            acts: Vec::new(),
            time,
            since: 0.0,
        }
    }

    /// The pose, with the whole turns that no spring knows of.
    fn shown(&self) -> Pose {
        Pose {
            yaw: self.pose.yaw + turns_of(&self.acts, self.time, |spec| spec.spins) * TAU,
            tilt: self.pose.tilt + turns_of(&self.acts, self.time, |spec| spec.flips) * DEGREES,
            ..self.pose
        }
    }
}

/// A bot that is alive. Tell it what goes on, let time pass and draw it as many
/// times a second as you like. Everything it does goes through springs, so it
/// finds its own way from one thing to the next.
///
/// ```
/// use botijo::{Bot, Gesture, Options, State};
///
/// let mut bot = Bot::new(Options::new("ada").state(State::Thinking));
///
/// // Thirty times a second:
/// bot.advance(1.0 / 30.0);
/// let drawing = bot.drawing();
///
/// // And when something happens:
/// bot.update(Options::new("ada").state(State::Success));
/// bot.play(Gesture::Nod);
/// # let _ = drawing;
/// ```
#[derive(Clone, Debug)]
pub struct Bot {
    options: Options,
    look: Look,
    pub(crate) posture: Posture,
    /// Where the pointer is, in pixels from the corner of the drawing.
    pointer: Option<Point>,
    /// Direction the bot is being pressed from.
    pressed: Option<f64>,
    /// What it was last told to look at. It goes before the option.
    target: Option<Point>,
    /// Whether it has something to do.
    is_awake: bool,
}

fn chase(rate: f64, seconds: f64) -> f64 {
    1.0 - (-rate * seconds).exp()
}

impl Bot {
    /// Brings a bot to life. It begins as its [still
    /// drawing](Drawing::still).
    pub fn new(options: impl Into<Options>) -> Self {
        let options = options.into();
        let look = Look::of(&options);
        let attention = options.look_at.and_then(|point| attention_to(options.size, point));
        let posture = Posture::still(&look, level_of(&options), attention);
        let is_awake = options.animate == Animate::Always;

        Self { options, look, posture, pointer: None, pressed: None, target: None, is_awake }
    }

    /// What it was last asked to be.
    pub fn options(&self) -> &Options {
        &self.options
    }

    /// Whether it has something to do. If not, there is no need to
    /// [`advance`](Self::advance) it until something else happens.
    pub fn is_awake(&self) -> bool {
        self.is_awake
    }

    /// Gives it new options. It finds its own way to its new look.
    pub fn update(&mut self, options: Options) {
        if options == self.options {
            return;
        }

        let mut before = mem::replace(&mut self.options, options);

        before.look_at = self.options.look_at;

        if before == self.options {
            self.hold();

            return;
        }

        self.direct();

        if self.is_still() { self.snap() } else { self.is_awake = true }
    }

    /// Performs a one-off gesture on top of what it is doing. It is a
    /// [`Gesture`] or a [`GestureSpec`] of your own.
    pub fn play(&mut self, gesture: impl Into<Arc<GestureSpec>>) {
        if !self.is_still() {
            self.act(&gesture.into());
            self.is_awake = true;
        }
    }

    /// Looks at a point from now on, whatever its options say. The point is in
    /// pixels from the top left corner of its drawing. `None` lets go.
    pub fn look_at(&mut self, point: impl Into<Option<Point>>) {
        self.target = point.into();
        self.hold();
    }

    /// Tells it how loud it is around it, from 0 to 1. It drives `speaking`
    /// and `listening`.
    pub fn set_level(&mut self, level: impl Into<Option<f64>>) {
        self.options.level = level.into();
        self.hold();
    }

    /// Tells it where the pointer is, in pixels from the top left corner of
    /// its drawing, or that it is gone. It matters to a bot that has
    /// `interactive`, `follow` or [`Animate::Hover`].
    pub fn set_pointer(&mut self, pointer: impl Into<Option<Point>>) {
        let was_hovered = self.is_hovered();

        self.pointer = pointer.into();

        if !self.is_hovered() {
            self.pressed = None;
        }

        if was_hovered != self.is_hovered() && !self.is_still() {
            self.is_awake = true;
        }
    }

    /// Tells it that the pointer is pressing it. Only an `interactive` bot
    /// cares.
    pub fn press(&mut self) {
        if !self.options.interactive || !self.is_hovered() {
            return;
        }

        let half = self.options.size / 2.0;

        self.pressed = self.pointer.map(|[x, y]| (y - half).atan2(x - half));

        if !self.is_still() {
            self.is_awake = true;
        }
    }

    /// Tells it that the pointer lets go.
    pub fn release(&mut self) {
        if self.pressed.take().is_some() {
            self.play(Gesture::Hop);
        }
    }

    /// Moves it forward in time, by some seconds. Returns whether it has
    /// anything left to do.
    ///
    /// After more than a second, it goes on as if only one had passed, since
    /// nobody was watching.
    pub fn advance(&mut self, seconds: f64) -> bool {
        if self.is_still() {
            return false;
        }

        let seconds = clamp(seconds, 0.0, LONGEST_FRAME);
        let speed = self.speed();
        // Springs go through the time of the bot, which may be faster than ours.
        let count = (seconds / LONGEST_STEP).max(seconds * speed / SAFE_STEP).ceil().max(1.0);

        for _ in 0..count as u32 {
            self.is_awake = self.step(seconds / count * speed);
        }

        self.is_awake
    }

    fn speed(&self) -> f64 {
        let speed = self.options.speed;

        if is_sound(speed) { clamp(speed, 0.0, FASTEST) } else { 1.0 }
    }

    /// The bot the way it is right now.
    pub fn drawing(&self) -> Drawing {
        let Self { look, posture, options, .. } = self;
        let Posture { form, tones, gaze, lid, skin, trail, acts, time, .. } = posture;

        Drawing {
            rig: Rig { tones: *tones, figure: form.figure.clone(), ..look.rig.clone() },
            pose: posture.shown(),
            moment: Moment {
                gaze: blinking(gaze, *lid),
                glyph: look.glyph,
                time: *time,
                dent: skin.dent,
                gleam: gleam_of(acts, *time),
                lag: trail.lag,
            },
            size: options.size,
            label: options.label.clone(),
        }
    }

    fn is_hovered(&self) -> bool {
        let inside = 0.0..=self.options.size;

        self.pointer.is_some_and(|point| point.iter().all(|axis| inside.contains(axis)))
    }

    /// Whether it never moves, whatever happens to it.
    fn is_still(&self) -> bool {
        self.options.animate == Animate::Never
    }

    /// Whether it is allowed to live its life right now.
    fn is_invited(&self) -> bool {
        match self.options.animate {
            Animate::Always => true,
            Animate::Hover => self.is_hovered(),
            Animate::Never => false,
        }
    }

    fn can_blink(&self) -> bool {
        self.look.state.blinks && self.is_invited()
    }

    /// Where it has to look, from -1 to 1 each way.
    fn attention(&self) -> Option<Point> {
        let follows = self.options.follow && self.look.state.follows && self.is_invited();

        [self.target, self.options.look_at, self.pointer.filter(|_| follows)]
            .into_iter()
            .flatten()
            .find_map(|point| attention_to(self.options.size, point))
    }

    /// Goes straight to where it should be when nothing is going to take it
    /// there.
    fn hold(&mut self) {
        if !self.is_invited() && !self.is_awake {
            self.snap();
        }
    }

    /// Takes it straight to the still drawing of its state.
    fn snap(&mut self) {
        let level = level_of(&self.options);

        self.posture = Posture::still(&self.look, level, self.attention());
        self.is_awake = false;
    }

    fn step(&mut self, seconds: f64) -> bool {
        let attention = self.attention();
        let target = self.heading(attention);
        let leap = match attention {
            Some(attention) if self.can_blink() => leap_of(&self.posture.pose, attention),
            _ => 0.0,
        };
        let Posture { pose, speed, .. } = &mut self.posture;

        integrate(pose, speed, &target, seconds, 1.0 + leap);

        let is_looking = self.move_eyes(seconds, leap);

        self.recolor(seconds);

        let is_morphing = self.posture.form.morph(&self.look.rig.figure, seconds);

        self.posture.skin.give_way(self.pressed, seconds);
        self.pass_time(seconds);

        let shown = self.posture.shown();
        let room = self.posture.form.figure.mold.room;

        self.posture.trail.follow(&shown, room, seconds);

        let Posture { pose, speed, skin, acts, fade, .. } = &self.posture;

        self.is_invited()
            || is_looking
            || is_morphing
            || !skin.is_calm()
            || !acts.is_empty()
            || fade.is_some()
            || !is_calm(pose, speed, &target)
    }

    /// Works out the pose it is heading to.
    fn heading(&self, attention: Option<Point>) -> Pose {
        let Posture { speed, acts, time, .. } = &self.posture;
        let level = level_of(&self.options);
        let mut pose = if self.is_invited() {
            self.life(level, attention)
        } else {
            self.look.pose_at(self.look.still(), level, attention)
        };

        self.react(&mut pose);
        perform(acts, *time, &mut pose);
        pose.sway = clamp(-speed.x * 0.09 - speed.tilt * 0.03, -SWAY, SWAY);

        pose
    }

    fn life(&self, level: Option<f64>, attention: Option<Point>) -> Pose {
        let Posture { pose: now, time, since, .. } = &self.posture;
        let Rig { traits, figure, .. } = &self.look.rig;
        let beat = Beat {
            time: *time,
            since: *since,
            phase: traits.phase,
            level,
            sides: figure.mold.sides,
        };
        let mut pose = aim(&self.look.state, traits, &beat);

        if self.look.state.glances {
            let [x, y] = glance_at(*time, traits.phase);

            pose.yaw += x * 0.36;
            pose.pitch -= y * 0.26;
        }

        if let Some(attention) = attention {
            attend(&mut pose, attention, Some(now));
        }

        pose
    }

    fn react(&self, pose: &mut Pose) {
        if !self.options.interactive {
            return;
        }

        if self.is_hovered() {
            pose.grow *= 1.1;
            pose.squash -= 0.03;
        }

        if self.pressed.is_some() {
            pose.squash += 0.05;
        }
    }

    /// People often blink when they turn to look at something else.
    fn blink(&mut self, leap: f64) -> f64 {
        let phase = self.look.rig.traits.phase;
        let Posture { time, leapt, .. } = &mut self.posture;

        if *time - *leapt > PAUSE && leap > noise(time.floor(), phase) {
            *leapt = *time;
        }

        blink_at(*time, phase).max(lid_at(*time - *leapt))
    }

    /// Returns whether its eyes still have to move.
    fn move_eyes(&mut self, seconds: f64, leap: f64) -> bool {
        let blink = if self.can_blink() { self.blink(leap) } else { 0.0 };
        let eyes = self.look.rig.traits.eyes;
        let Posture { pose, time, gaze, goal, lid, .. } = &mut self.posture;
        let next = *lid + (blink - *lid) * chase(LID_RATE, seconds);
        let aim = goal_of(goal.take(), eyes, pose, *time, self.look.glyph);

        *lid = if next < OPEN { 0.0 } else { next };

        let is_moving = chase_gaze(gaze, &aim.gaze, chase(GAZE_RATE, seconds));

        *goal = Some(aim);
        is_moving || *lid > 0.0
    }

    fn recolor(&mut self, seconds: f64) {
        let Rig { tones: goal, finish, .. } = &self.look.rig;
        let Posture { tones, fade, .. } = &mut self.posture;
        let Some(Fade { from, progress }) = fade else { return };

        *progress += seconds / FADE;

        if *progress < 1.0 {
            *tones = mix_tones(from, goal, ease(*progress), *finish);
        } else {
            *tones = *goal;
            *fade = None;
        }
    }

    /// Repeats the gesture of its state when it is time to.
    fn encore(&mut self, seconds: f64) {
        let since = self.posture.since;
        let is_due = |period: f64| ((since + seconds) / period).floor() > (since / period).floor();
        let gesture = match &self.look.state.every {
            Some((gesture, period)) if self.is_invited() && is_due(*period) => Arc::clone(gesture),
            _ => return,
        };

        self.act(&gesture);
    }

    fn pass_time(&mut self, seconds: f64) {
        self.encore(seconds);

        let is_invited = self.is_invited();
        let Posture { time, since, acts, .. } = &mut self.posture;

        if is_invited || !acts.is_empty() {
            *time += seconds;
        }

        *since += seconds;
        acts.retain(|act| !act.is_over(*time));
    }

    /// Kicks never add up, however fast they come: the body would fly apart.
    fn act(&mut self, spec: &Arc<GestureSpec>) {
        let Posture { acts, pose, speed, time, .. } = &mut self.posture;
        let before = acts.iter().position(|act| act.is(spec));

        if !(spec.seconds > 0.0 && is_sound(spec.seconds)) {
            return;
        }

        if let Some(before) = before {
            let is_recent = *time - acts[before].start < RECOIL;

            if is_recent || spec.spins != 0 || spec.flips != 0 {
                return;
            }

            acts.remove(before);
        }

        for (channel, value) in &spec.kicks {
            if is_sound(*value) && (*channel != Channel::Y || pose.y > HIGH) {
                speed[*channel] = *value;
            }
        }

        acts.push(Act { spec: Arc::clone(spec), start: *time });
    }

    /// Only a whole turn puts the pattern on a fabric back where it was.
    fn unroll(&mut self) {
        let Rig { figure, finish, .. } = &self.look.rig;
        let lap = if finish.is_fabric() { TAU } else { TAU / f64::from(figure.mold.sides) };
        let roll = &mut self.posture.pose.roll;

        *roll -= whole(*roll / lap) * lap;
    }

    /// Turns to what its options say now.
    fn direct(&mut self) {
        let look = Look::of(&self.options);
        let previous = mem::replace(&mut self.look, look);
        let rig = &self.look.rig;

        self.posture.goal = None;

        if rig.tones.paint != previous.rig.tones.paint {
            self.posture.fade = Some(Fade { from: self.posture.tones, progress: 0.0 });
        }

        if rig.finish != previous.rig.finish && self.posture.fade.is_none() {
            self.posture.tones = rig.tones;
        }

        let is_someone_else = self.look.identity() != previous.identity();

        self.recolor(0.0);

        if is_someone_else {
            self.act(&Arc::new(jolt()));
        }

        if self.look.state.is_like(&previous.state) {
            return;
        }

        self.posture.since = 0.0;
        self.unroll();

        if let Some(gesture) = self.look.state.enter.clone() {
            self.act(&gesture);
        }
    }
}
