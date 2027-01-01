use std::{
    mem,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use botijo::{Animate, Bot, GestureSpec, Options, Portrait, StateSpec};
use gpui::{
    Context, Hitbox, IntoElement, ParentElement as _, Pixels, Point, Render, Styled as _, Window,
    WindowId, div, px,
};

use crate::{color::rgb_of, paint::canvas_of, place::Place, print::Print, stage::Stage};

/// Room that pictures leave around the canvas for jumps, as a share of its side.
pub(crate) const MARGIN: f64 = 0.3;

/// A bot with no frame on its way for longer than this was not on the screen. It
/// goes on from where it was, so nobody sees it leap.
const ABSENCE: Duration = Duration::from_millis(100);

/// What the pointer does.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Touch {
    Move,
    Press,
    Release,
    Leave,
}

/// A living bot that your app keeps, to tell it things when they happen. Put it
/// in the tree as any other view. If you only change its options,
/// [`botijo`](crate::botijo()) is enough.
///
/// ```no_run
/// use botijo_gpui::{BotijoView, Gesture, Options, State};
/// use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*};
///
/// struct Assistant {
///     face: Entity<BotijoView>,
/// }
///
/// impl Assistant {
///     fn new(cx: &mut Context<Self>) -> Self {
///         let ada = Options::new("ada").size(160.0).follow(true);
///
///         Self { face: cx.new(|cx| BotijoView::new(ada, cx)) }
///     }
///
///     fn send(&mut self, cx: &mut Context<Self>) {
///         self.face.update(cx, |face, cx| {
///             face.set_state(State::Thinking, cx);
///             face.play(Gesture::Nod, cx);
///         });
///     }
/// }
///
/// impl Render for Assistant {
///     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
///         div().child(self.face.clone())
///     }
/// }
/// ```
pub struct BotijoView {
    portrait: Portrait,
    stage: Stage,
    print: Option<Rc<Print>>,
    /// Where it was last seen.
    place: Option<Place>,
    /// Where the pointer is in the window, if it is in it.
    pointer: Option<Point<Pixels>>,
    /// The last place of the pointer that it knows of.
    known: Option<Point<Pixels>>,
    /// What it has been told to look at in the window.
    target: Option<Point<Pixels>>,
    /// The window that owes it a frame.
    waiting: Option<WindowId>,
    /// When it last moved, while it does.
    moved: Option<Instant>,
}

impl BotijoView {
    /// Brings a bot to life.
    pub fn new(options: impl Into<Options>, cx: &mut Context<Self>) -> Self {
        cx.on_release(|view, cx| {
            view.print = None;
            view.stage.clone().sweep(None, cx);
        })
        .detach();

        Self {
            portrait: Portrait::new(options).margin(MARGIN),
            stage: Stage::of(cx),
            print: None,
            place: None,
            pointer: None,
            known: None,
            target: None,
            waiting: None,
            moved: None,
        }
    }

    /// The bot, to ask about it.
    pub fn bot(&self) -> &Bot {
        self.portrait.bot()
    }

    /// What it was last asked to be.
    pub fn options(&self) -> &Options {
        self.bot().options()
    }

    /// Gives it new options. It finds its own way to its new look.
    pub fn set_options(&mut self, options: impl Into<Options>, cx: &mut Context<Self>) {
        let options = options.into();

        if options != *self.options() {
            self.portrait.bot_mut().update(options);
            self.rouse(cx);
        }
    }

    /// Changes what it is doing and leaves the rest as it is.
    pub fn set_state(&mut self, state: impl Into<Arc<StateSpec>>, cx: &mut Context<Self>) {
        self.set_options(self.options().clone().state(state), cx);
    }

    /// Performs a one-off gesture on top of what it is doing: a
    /// [`Gesture`](crate::Gesture) or a [`GestureSpec`] of your own.
    pub fn play(&mut self, gesture: impl Into<Arc<GestureSpec>>, cx: &mut Context<Self>) {
        self.portrait.bot_mut().play(gesture);
        self.rouse(cx);
    }

    /// Looks at a point of the window from now on, whatever its options say.
    /// `None` lets go.
    pub fn look_at(&mut self, point: impl Into<Option<Point<Pixels>>>, cx: &mut Context<Self>) {
        let target = point.into();

        if target != self.target {
            self.target = target;
            self.rouse(cx);
        }
    }

    /// Tells it how loud it is around it, from 0 to 1. It drives `speaking` and
    /// `listening`. With `None` it makes it up.
    pub fn set_level(&mut self, level: impl Into<Option<f64>>, cx: &mut Context<Self>) {
        self.portrait.bot_mut().set_level(level);
        self.rouse(cx);
    }

    /// Asks to be painted, unless it is going to be anyway.
    fn rouse(&self, cx: &mut Context<Self>) {
        if self.waiting.is_none() {
            cx.notify();
        }
    }

    /// Whether it cares about the pointer.
    pub(crate) fn listens(&self) -> bool {
        let Options { follow, interactive, animate, .. } = self.options();

        *follow || *interactive || *animate == Animate::Hover
    }

    /// Whether that is the last place where it was seen. If it is in several, it
    /// minds the pointer from there.
    pub(crate) fn is_in(&self, place: Place) -> bool {
        self.place == Some(place)
    }

    /// Gets ready to be seen in some place, and hands over its picture.
    pub(crate) fn pose(
        &mut self,
        place: Place,
        hitbox: &Hitbox,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Rc<Print>> {
        let now = cx.background_executor().now();

        if self.waiting.is_none() && self.moved.is_some_and(|moved| now - moved > ABSENCE) {
            self.moved = Some(now);
        }

        self.place = Some(place);
        self.catch_up(window);
        self.portrait.set_text_color(rgb_of(window.text_style().color));
        self.look_around(hitbox, window);

        if !self.paint(window) {
            let print = match &self.print {
                Some(print) => print.again(),
                None => Print::of(self.portrait.picture(), &self.stage),
            };

            if print.is_some() {
                self.show(print, window);
            }
        }

        self.wait(window, cx);
        self.print.clone()
    }

    /// Changes its picture for another one.
    fn show(&mut self, print: Option<Print>, window: &Window) {
        if mem::replace(&mut self.print, print.map(Rc::new)).is_some() {
            self.stage.sweep_later(window);
        }
    }

    /// Nobody can see it there, so its picture would only take room.
    pub(crate) fn hide(&mut self, window: &Window) {
        self.show(None, window);
    }

    /// Reacts to the pointer.
    pub(crate) fn feel(
        &mut self,
        touch: Touch,
        hitbox: &Hitbox,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.known = Some(window.mouse_position());
        self.pointer = self.known.filter(|_| !matches!(touch, Touch::Leave));
        self.look_around(hitbox, window);

        match touch {
            Touch::Press => self.portrait.bot_mut().press(),
            Touch::Release => self.portrait.bot_mut().release(),
            Touch::Move | Touch::Leave => {}
        }

        self.wait(window, cx);
    }

    /// Finds out where the pointer has gone while it was not there to hear of
    /// it, or did not care.
    fn catch_up(&mut self, window: &Window) {
        let point = window.mouse_position();

        if self.known.replace(point) != Some(point) {
            self.pointer = window.is_window_hovered().then_some(point);
        }
    }

    /// Tells the bot where things are from where it stands. The pointer is gone
    /// for it if there is something in between.
    fn look_around(&mut self, hitbox: &Hitbox, window: &Window) {
        let Some(place) = self.place else { return };
        let size = self.options().size;
        let locate = |point: Point<Pixels>| place.locate(point, size);
        let is_covered =
            |point: &Point<Pixels>| hitbox.bounds.contains(point) && !hitbox.is_hovered(window);
        let pointer = self.pointer.filter(|point| !is_covered(point)).map(locate);
        let target = self.target.map(locate);
        let bot = self.portrait.bot_mut();

        bot.set_pointer(pointer);
        bot.look_at(target);
    }

    /// Paints it again if there is something new to see. Returns whether there
    /// was.
    fn paint(&mut self, window: &Window) -> bool {
        let Self { portrait, stage, place: Some(place), .. } = self else { return false };
        let Some(picture) = stage.charge(|| portrait.paint(place.side())) else { return false };
        let print = Print::of(picture, stage);

        self.show(print, window);
        true
    }

    /// Asks the window for another frame, if the bot has something to do.
    fn wait(&mut self, window: &Window, cx: &mut Context<Self>) {
        let id = window.window_handle().window_id();

        if !self.bot().is_awake() || self.waiting == Some(id) {
            return;
        }

        let view = cx.weak_entity();

        self.waiting = Some(id);
        self.moved.get_or_insert_with(|| cx.background_executor().now());
        window.on_next_frame(move |window, cx| {
            // It may be gone by then.
            let _ = view.update(cx, |view, cx| view.live(window, cx));
        });
    }

    /// Lives through the time since the last frame, or since its last turn if it
    /// had to wait for the others.
    fn live(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.waiting = None;

        if !self.stage.has_time(cx) {
            self.wait(window, cx);

            return;
        }

        let now = cx.background_executor().now();
        let seconds = self.moved.replace(now).map_or(0.0, |last| (now - last).as_secs_f64());

        if !self.portrait.advance(seconds) {
            self.moved = None;
        }

        if self.paint(window) { cx.notify() } else { self.wait(window, cx) }
    }
}

impl Render for BotijoView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex_none().size(side_of(self.options())).child(canvas_of(cx.entity()))
    }
}

/// How much a bot takes in a layout.
pub(crate) fn side_of(options: &Options) -> Pixels {
    let size = options.size as f32;

    px(if size.is_finite() { size.max(0.0) } else { 0.0 })
}

#[cfg(all(test, feature = "gpui-0-2"))]
mod tests;
