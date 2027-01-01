use std::sync::Arc;

use crate::{
    core::{
        color::Rgb,
        geometry::Point,
        mold::Mold,
        shapes::{Shape, mold_of},
        traits::Eyes,
    },
    motion::states::{State, StateSpec},
    names::named,
    render::{
        badge::{Badge, BadgeCorner},
        finishes::Finish,
    },
};

/// How many times faster than usual a bot can live. Nobody would tell it from
/// one that lives faster, and each second of its life takes some work.
pub(crate) const FASTEST: f64 = 100.0;

/// The body of a bot: one of the built-in ones or one of your own.
#[derive(Clone, Debug, PartialEq)]
pub enum Silhouette {
    /// One of the built-in ones.
    Shape(Shape),
    /// Your own, built with [`define_shape`](crate::define_shape).
    Mold(Arc<Mold>),
}

impl Silhouette {
    pub(crate) fn mold(&self) -> Arc<Mold> {
        match self {
            Self::Shape(shape) => mold_of(*shape),
            Self::Mold(mold) => Arc::clone(mold),
        }
    }
}

impl From<Shape> for Silhouette {
    fn from(shape: Shape) -> Self {
        Self::Shape(shape)
    }
}

impl From<Mold> for Silhouette {
    fn from(mold: Mold) -> Self {
        Self::Mold(Arc::new(mold))
    }
}

impl From<Arc<Mold>> for Silhouette {
    fn from(mold: Arc<Mold>) -> Self {
        Self::Mold(mold)
    }
}

named! {
    /// When a bot is allowed to move.
    pub enum Animate ("way to animate") {
        /// All the time.
        Always = "true",
        /// Only while the pointer is on it.
        Hover = "hover",
        /// Never. Some people prefer it, so ask their system.
        Never = "false",
    }
}

#[expect(clippy::derivable_impls, reason = "`named!` has no room for `#[default]`")]
impl Default for Animate {
    fn default() -> Self {
        Self::Always
    }
}

/// Everything you can ask of a bot. Only its name is needed, and not even that.
///
/// ```
/// use botijo::{Color, Finish, Options, State};
///
/// let ada = Options::new("ada")
///     .state(State::Thinking)
///     .color(Color::Grape)
///     .finish(Finish::Plush);
/// # let _ = ada;
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options {
    /// Any text. The same name always gives the same bot.
    pub name: String,
    /// What the bot is doing.
    pub state: Arc<StateSpec>,
    /// Its body. Picked from the name if there is none.
    pub shape: Option<Silhouette>,
    /// Its colour on the side that faces the light and on the other one.
    /// Picked from the name if there is none.
    pub color: Option<[Rgb; 2]>,
    /// Its eyes. Picked from the name if there are none.
    pub eyes: Option<Eyes>,
    /// What it is made of.
    pub finish: Finish,
    /// A dot or a sign. If there is none, that of the state.
    pub badge: Option<Badge>,
    /// Which corner the badge follows.
    pub badge_corner: BadgeCorner,
    /// A colour for the badge, instead of its own.
    pub badge_color: Option<Rgb>,
    /// Leaves room for a shadow under the bot.
    pub shadow: bool,
    /// Width and height, in pixels. Below 48 it has fewer details.
    pub size: f64,
    /// When it is allowed to move.
    pub animate: Animate,
    /// Looks at the pointer wherever it goes.
    pub follow: bool,
    /// Where it looks, whatever its state, in pixels from the top left corner
    /// of its drawing.
    pub look_at: Option<Point>,
    /// Perks up under the pointer and gives way when pressed.
    pub interactive: bool,
    /// Loudness from 0 to 1 that drives `speaking` and `listening`.
    pub level: Option<f64>,
    /// How many times faster than usual it moves.
    pub speed: f64,
    /// Accessible name. Without one, screen readers skip its drawings.
    pub label: Option<String>,
}

const SIZE: f64 = 64.0;

impl Options {
    /// The bot of a name, doing nothing in particular.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            state: State::Idle.into(),
            shape: None,
            color: None,
            eyes: None,
            finish: Finish::default(),
            badge: None,
            badge_corner: BadgeCorner::default(),
            badge_color: None,
            shadow: false,
            size: SIZE,
            animate: Animate::default(),
            follow: false,
            look_at: None,
            interactive: false,
            level: None,
            speed: 1.0,
            label: None,
        }
    }

    /// Any text. The same name always gives the same bot.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// What the bot is doing: a [`State`] or a [`StateSpec`] of your own.
    pub fn state(mut self, state: impl Into<Arc<StateSpec>>) -> Self {
        self.state = state.into();
        self
    }

    /// Its body: a [`Shape`] or what [`define_shape`](crate::define_shape)
    /// makes, instead of the one its name picks.
    pub fn shape(mut self, shape: impl Into<Silhouette>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Its colour, instead of the one its name picks.
    pub fn color(mut self, color: impl Into<Rgb>) -> Self {
        let color = color.into();

        self.color = Some([color, color]);
        self
    }

    /// Two colours, for a body that goes from the side that faces the light to
    /// the other.
    pub fn colors(mut self, light: impl Into<Rgb>, shade: impl Into<Rgb>) -> Self {
        self.color = Some([light.into(), shade.into()]);
        self
    }

    /// Its eyes, instead of those its name picks.
    pub fn eyes(mut self, eyes: Eyes) -> Self {
        self.eyes = Some(eyes);
        self
    }

    /// What it is made of. It is [`Finish::Gloss`] unless you say otherwise.
    pub fn finish(mut self, finish: Finish) -> Self {
        self.finish = finish;
        self
    }

    /// A dot or a sign made of the same as the body. [`Badge::Hidden`] hides
    /// that of a state.
    pub fn badge(mut self, badge: Badge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// Which corner the badge follows. It is the top right one unless you say
    /// otherwise.
    pub fn badge_corner(mut self, corner: BadgeCorner) -> Self {
        self.badge_corner = corner;
        self
    }

    /// A colour for the badge, instead of its own.
    pub fn badge_color(mut self, color: impl Into<Rgb>) -> Self {
        self.badge_color = Some(color.into());
        self
    }

    /// Whether to leave room for a shadow under the bot.
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Width and height, in pixels. It is 64 unless you say otherwise. Below
    /// 48 it has fewer details, which nobody would see.
    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    /// When it is allowed to move. Always, unless you say otherwise.
    pub fn animate(mut self, animate: Animate) -> Self {
        self.animate = animate;
        self
    }

    /// Whether to look at the pointer wherever it goes. Tell it where that is
    /// with [`Bot::set_pointer`](crate::Bot::set_pointer).
    pub fn follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    /// Looks at a point whatever its state, in pixels from the top left corner
    /// of its drawing.
    pub fn look_at(mut self, point: impl Into<Option<Point>>) -> Self {
        self.look_at = point.into();
        self
    }

    /// Whether to perk up under the pointer and give way when pressed.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Loudness from 0 to 1 that drives `speaking` and `listening`. Without
    /// one, both make it up.
    pub fn level(mut self, level: impl Into<Option<f64>>) -> Self {
        self.level = level.into();
        self
    }

    /// How many times faster than usual it moves.
    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    /// Accessible name. Without one, screen readers skip its drawings.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::new("")
    }
}

impl From<&str> for Options {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl From<String> for Options {
    fn from(name: String) -> Self {
        Self::new(name)
    }
}
