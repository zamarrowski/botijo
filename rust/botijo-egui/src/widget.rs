use std::sync::Arc;

use botijo::{
    Animate, Badge, BadgeCorner, Eyes, Finish, GestureSpec, Options, Rgb, Silhouette, StateSpec,
};
use egui::{AsIdSalt, IdSalt, Pos2, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo};

use crate::{
    place::{MARGIN, Place},
    stage::Stage,
};

/// A living bot.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use botijo_egui::{Botijo, Finish, State};
///
/// ui.add(Botijo::new("ada").state(State::Thinking).finish(Finish::Plush).size(96.0));
/// # });
/// ```
///
/// It takes a square of its [`size`](Self::size) in the layout. Jumps and
/// shadows may be painted a bit out of it, over what is around.
///
/// To make it do something, call [`play`](crate::ResponseExt::play) on its
/// [`Response`].
#[derive(Clone, Debug)]
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Botijo {
    options: Options,
    enter: Option<Arc<GestureSpec>>,
    look_at: Option<Pos2>,
    sense: Option<Sense>,
    id_salt: Option<IdSalt>,
}

/// What the widget adds to a bot.
impl Botijo {
    /// The bot of a name, or of all the [`Options`] that you already have.
    pub fn new(options: impl Into<Options>) -> Self {
        Self { options: options.into(), enter: None, look_at: None, sense: None, id_salt: None }
    }

    /// What tells it apart from its neighbours. Give one to bots that come and
    /// go or change places, as in a list, so that each one keeps its own life.
    #[inline]
    pub fn id_salt(mut self, id_salt: impl AsIdSalt) -> Self {
        self.id_salt = Some(IdSalt::new(id_salt));
        self
    }

    /// What it reacts to. An [`interactive`](Self::interactive) bot senses
    /// clicks, and any other only senses the pointer, unless you say
    /// otherwise.
    #[inline]
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = Some(sense);
        self
    }

    /// A gesture to play the first time that it is seen, such as
    /// [`Gesture::Pop`](crate::Gesture::Pop).
    #[inline]
    pub fn enter(mut self, gesture: impl Into<Arc<GestureSpec>>) -> Self {
        self.enter = Some(gesture.into());
        self
    }

    /// Looks at a point of the ui whatever its state, such as the centre of
    /// the `rect` of some other [`Response`].
    #[inline]
    pub fn look_at(mut self, point: impl Into<Option<Pos2>>) -> Self {
        self.look_at = point.into();
        self
    }
}

/// What the bot is like, as in [`Options`].
impl Botijo {
    /// What the bot is doing: a [`State`](crate::State) or a [`StateSpec`] of
    /// your own.
    #[inline]
    pub fn state(mut self, state: impl Into<Arc<StateSpec>>) -> Self {
        self.options = self.options.state(state);
        self
    }

    /// Its body: a [`Shape`](crate::Shape) or what
    /// [`define_shape`](botijo::define_shape) makes, instead of the one its
    /// name picks.
    #[inline]
    pub fn shape(mut self, shape: impl Into<Silhouette>) -> Self {
        self.options = self.options.shape(shape);
        self
    }

    /// Its colour, instead of the one its name picks.
    #[inline]
    pub fn color(mut self, color: impl Into<Rgb>) -> Self {
        self.options = self.options.color(color);
        self
    }

    /// Two colours, for a body that goes from the side that faces the light to
    /// the other.
    #[inline]
    pub fn colors(mut self, light: impl Into<Rgb>, shade: impl Into<Rgb>) -> Self {
        self.options = self.options.colors(light, shade);
        self
    }

    /// Its eyes, instead of those its name picks.
    #[inline]
    pub fn eyes(mut self, eyes: Eyes) -> Self {
        self.options = self.options.eyes(eyes);
        self
    }

    /// What it is made of. It is [`Finish::Gloss`] unless you say otherwise.
    #[inline]
    pub fn finish(mut self, finish: Finish) -> Self {
        self.options = self.options.finish(finish);
        self
    }

    /// A dot or a sign made of the same as the body.
    #[inline]
    pub fn badge(mut self, badge: Badge) -> Self {
        self.options = self.options.badge(badge);
        self
    }

    /// Which corner the badge follows. It is the top right one unless you say
    /// otherwise.
    #[inline]
    pub fn badge_corner(mut self, corner: BadgeCorner) -> Self {
        self.options = self.options.badge_corner(corner);
        self
    }

    /// A colour for the badge, instead of its own.
    #[inline]
    pub fn badge_color(mut self, color: impl Into<Rgb>) -> Self {
        self.options = self.options.badge_color(color);
        self
    }

    /// Whether to leave room for a shadow under the bot.
    #[inline]
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.options = self.options.shadow(shadow);
        self
    }

    /// Width and height, in points. It is 64 unless you say otherwise. Below
    /// 48 it has fewer details, which nobody would see.
    #[inline]
    pub fn size(mut self, size: f32) -> Self {
        self.options = self.options.size(size.into());
        self
    }

    /// When it is allowed to move. Always, unless you say otherwise.
    #[inline]
    pub fn animate(mut self, animate: Animate) -> Self {
        self.options = self.options.animate(animate);
        self
    }

    /// Whether to look at the pointer wherever it goes in the window.
    #[inline]
    pub fn follow(mut self, follow: bool) -> Self {
        self.options = self.options.follow(follow);
        self
    }

    /// Whether to perk up under the pointer and give way when pressed. It
    /// senses clicks then, so ask its [`Response`] if it was `clicked()`.
    #[inline]
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.options = self.options.interactive(interactive);
        self
    }

    /// Loudness from 0 to 1 that drives `speaking` and `listening`. Give it
    /// the latest on each frame. Without one, both make it up.
    #[inline]
    pub fn level(mut self, level: impl Into<Option<f32>>) -> Self {
        self.options = self.options.level(level.into().map(f64::from));
        self
    }

    /// How many times faster than usual it moves.
    #[inline]
    pub fn speed(mut self, speed: f32) -> Self {
        self.options = self.options.speed(speed.into());
        self
    }

    /// What a screen reader says. Without one, it is only a picture.
    #[inline]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.options = self.options.label(label);
        self
    }
}

impl Botijo {
    /// Takes its square in the layout.
    fn allocate(&self, ui: &mut Ui) -> (Rect, Response) {
        let side = self.options.size as f32;
        let side = if side.is_finite() { side.max(0.0) } else { 0.0 };
        let size = Vec2::splat(side);
        let sense = self.sense.unwrap_or_else(|| {
            if self.options.interactive { Sense::click() } else { Sense::hover() }
        });

        match self.id_salt {
            Some(salt) => {
                let id = ui.make_persistent_id(salt);
                let (_, rect) = ui.allocate_space(size);
                // A layout that justifies gives more room than it is asked for.
                let square = ui.layout().align_size_within_rect(size, rect);

                (square, ui.interact(rect, id, sense))
            }
            None => ui.allocate_exact_size(size, sense),
        }
    }
}

/// Whether egui only wants to know how large things are, as it does when it
/// finds a new grid or a window changes size. Nobody is going to see this pass,
/// but that does not mean that the bot has gone.
fn is_rehearsal(ui: &Ui) -> bool {
    ui.ctx().will_discard() || (ui.is_sizing_pass() && !ui.is_visible())
}

impl Widget for Botijo {
    fn ui(self, ui: &mut Ui) -> Response {
        let (square, response) = self.allocate(ui);
        let Self { mut options, enter, look_at, .. } = self;
        let is_in_sight =
            square.is_positive() && ui.is_rect_visible(square.expand(square.width() * MARGIN));

        if let Some(label) = &options.label {
            response.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), label));
        }

        if let Some(point) = look_at {
            let [x, y]: [f32; 2] = (point - square.min).into();

            options = options.look_at([x.into(), y.into()]);
        }

        let stage = ui.ctx().plugin_or_default::<Stage>();
        let mut stage = stage.lock();

        if !is_in_sight {
            if !is_rehearsal(ui) {
                stage.hide(ui.ctx(), response.id);
            } else if let Some(actor) = stage.keep(ui.ctx(), response.id) {
                // The next pass brings the time again, but not the clicks.
                actor.feel(ui, square, &response);
            }

            return response;
        }

        let actor = stage.show(ui.ctx(), response.id, options, enter);

        actor.feel(ui, square, &response);

        if actor.advance(ui.input(|input| input.time)) {
            ui.ctx().request_repaint();
        }

        actor.paint(ui, Place::of(ui, square));
        response
    }
}
