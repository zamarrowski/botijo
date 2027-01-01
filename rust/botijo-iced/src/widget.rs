use std::{cell::RefCell, mem, sync::Arc};

use botijo::{
    Animate, Badge, BadgeCorner, Eyes, Finish, GestureSpec, Options, Rgb, Silhouette, StateSpec,
};
use iced_core::{
    Clipboard, Element, Event, Layout, Length, Pixels, Point, Rectangle, Shell, Size, Widget,
    image::{self, Handle},
    layout, mouse, renderer, touch,
    widget::{Id, Operation, Tree, tree},
    window,
};

use crate::{
    actor::{Actor, Part, from_corner},
    density::Ask,
};

/// A living bot.
///
/// ```
/// use botijo_iced::{Finish, State, botijo};
/// use iced::Element;
///
/// fn view<'a>() -> Element<'a, ()> {
///     botijo("ada").state(State::Thinking).finish(Finish::Plush).size(96).into()
/// }
/// # let _ = view();
/// ```
///
/// It takes a square of its [`size`](Self::size) in the layout. Jumps and
/// shadows may be painted a bit out of it, over what is around.
///
/// In a `tooltip` it keeps still, because iced draws what is in there but never
/// tells it the time.
///
/// To make it do something, give it an [`id`](Self::id) and
/// [`play`](crate::play) a gesture.
#[derive(Clone, Debug)]
pub struct Botijo<Message> {
    options: Options,
    id: Option<Id>,
    enter: Option<Arc<GestureSpec>>,
    look_at: Option<Point>,
    scale_factor: Option<f32>,
    on_press: Option<Message>,
}

/// The bot of a name, or of all the [`Options`] that you already have.
pub fn botijo<Message>(options: impl Into<Options>) -> Botijo<Message> {
    Botijo::new(options)
}

/// What the widget adds to a bot.
impl<Message> Botijo<Message> {
    /// The bot of a name, or of all the [`Options`] that you already have.
    pub fn new(options: impl Into<Options>) -> Self {
        Self {
            options: options.into(),
            id: None,
            enter: None,
            look_at: None,
            scale_factor: None,
            on_press: None,
        }
    }

    /// What [`play`](crate::play) finds it by.
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The message to publish when someone clicks on it. Without one, clicks
    /// go to what is around it. An [`interactive`](Self::interactive) bot also
    /// shows that it can be clicked.
    pub fn on_press(self, message: Message) -> Self {
        self.on_press_maybe(Some(message))
    }

    /// The message to publish when someone clicks on it, if any.
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// A gesture to play the first time that it is seen, such as
    /// [`Gesture::Pop`](crate::Gesture::Pop).
    pub fn enter(mut self, gesture: impl Into<Arc<GestureSpec>>) -> Self {
        self.enter = Some(gesture.into());
        self
    }

    /// Looks at a point of the window whatever its state. In a scrollable, it
    /// is a point of what it scrolls.
    pub fn look_at(mut self, point: impl Into<Option<Point>>) -> Self {
        self.look_at = point.into();
        self
    }

    /// How many pixels of the screen there are in each logical one. It finds
    /// out on its own when iced draws with the graphics card. The software
    /// renderer does not tell, so give it what
    /// [`window::scale_factor`](iced_runtime::window::scale_factor) says, or it will be
    /// blurred on a dense screen.
    pub fn scale_factor(mut self, scale_factor: f32) -> Self {
        self.scale_factor = Some(scale_factor).filter(|factor| *factor > 0.0);
        self
    }
}

/// What the bot is like, as in [`Options`].
impl<Message> Botijo<Message> {
    /// What the bot is doing: a [`State`](crate::State) or a [`StateSpec`] of
    /// your own.
    pub fn state(mut self, state: impl Into<Arc<StateSpec>>) -> Self {
        self.options = self.options.state(state);
        self
    }

    /// Its body: a [`Shape`](crate::Shape) or what
    /// [`define_shape`](botijo::define_shape) makes, instead of the one its
    /// name picks.
    pub fn shape(mut self, shape: impl Into<Silhouette>) -> Self {
        self.options = self.options.shape(shape);
        self
    }

    /// Its colour, instead of the one its name picks.
    pub fn color(mut self, color: impl Into<Rgb>) -> Self {
        self.options = self.options.color(color);
        self
    }

    /// Two colours, for a body that goes from the side that faces the light to
    /// the other.
    pub fn colors(mut self, light: impl Into<Rgb>, shade: impl Into<Rgb>) -> Self {
        self.options = self.options.colors(light, shade);
        self
    }

    /// Its eyes, instead of those its name picks.
    pub fn eyes(mut self, eyes: Eyes) -> Self {
        self.options = self.options.eyes(eyes);
        self
    }

    /// What it is made of. It is [`Finish::Gloss`] unless you say otherwise.
    pub fn finish(mut self, finish: Finish) -> Self {
        self.options = self.options.finish(finish);
        self
    }

    /// A dot or a sign made of the same as the body.
    pub fn badge(mut self, badge: Badge) -> Self {
        self.options = self.options.badge(badge);
        self
    }

    /// Which corner the badge follows. It is the top right one unless you say
    /// otherwise.
    pub fn badge_corner(mut self, corner: BadgeCorner) -> Self {
        self.options = self.options.badge_corner(corner);
        self
    }

    /// A colour for the badge, instead of its own.
    pub fn badge_color(mut self, color: impl Into<Rgb>) -> Self {
        self.options = self.options.badge_color(color);
        self
    }

    /// Whether to leave room for a shadow under the bot.
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.options = self.options.shadow(shadow);
        self
    }

    /// Width and height. It is 64 unless you say otherwise. Below 48 it has
    /// fewer details, which nobody would see.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.options = self.options.size(size.into().0.into());
        self
    }

    /// When it is allowed to move. Always, unless you say otherwise.
    pub fn animate(mut self, animate: Animate) -> Self {
        self.options = self.options.animate(animate);
        self
    }

    /// Whether to look at the pointer wherever it goes in the window.
    pub fn follow(mut self, follow: bool) -> Self {
        self.options = self.options.follow(follow);
        self
    }

    /// Whether to perk up under the pointer and give way when pressed.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.options = self.options.interactive(interactive);
        self
    }

    /// Loudness from 0 to 1 that drives `speaking` and `listening`. Give it
    /// the latest in each `view`. Without one, both make it up.
    pub fn level(mut self, level: impl Into<Option<f32>>) -> Self {
        self.options = self.options.level(level.into().map(f64::from));
        self
    }

    /// How many times faster than usual it moves.
    pub fn speed(mut self, speed: f32) -> Self {
        self.options = self.options.speed(speed.into());
        self
    }

    /// What it is called, for the tests of your app to find it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.options = self.options.label(label);
        self
    }
}

fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

fn is_release(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
    )
}

/// Whether the finger that was touching the window is not there any more.
fn is_farewell(event: &Event) -> bool {
    matches!(
        event,
        Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
    )
}

impl<Message: Clone> Botijo<Message> {
    fn side(&self) -> f32 {
        let side = self.options.size as f32;

        if side.is_finite() { side.max(0.0) } else { 0.0 }
    }

    /// The canvas, in the middle of what the layout gave it. That can be more
    /// than it asked for, as in a `button` that has a size of its own.
    fn square_in(&self, bounds: Rectangle) -> Rectangle {
        let side = self.side().min(bounds.width).min(bounds.height);

        Rectangle {
            x: bounds.center_x() - side / 2.0,
            y: bounds.center_y() - side / 2.0,
            width: side,
            height: side,
        }
    }

    /// The options of a bot that lives in that square.
    fn options_in(&self, square: Rectangle) -> Options {
        let options = self.options.clone().size(square.width.into());

        match self.look_at {
            Some(point) => options.look_at(from_corner(point, square)),
            None => options,
        }
    }

    /// Ends a press, which was a click if the pointer is still over the bot.
    fn release(&self, actor: &mut Actor, is_over: bool, shell: &mut Shell<'_, Message>) {
        actor.bot().release();

        if !mem::take(&mut actor.is_pressed) {
            return;
        }

        if let Some(message) = self.on_press.clone().filter(|_| is_over) {
            shell.publish(message);
        }

        shell.capture_event();
    }

    /// Tells the bot what the pointer does, and the app about clicks.
    fn feel(
        &self,
        actor: &mut Actor,
        event: &Event,
        square: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let is_over = cursor.is_over(square) && !shell.is_event_captured();

        actor.feel(cursor, square);

        if is_press(event) && is_over {
            actor.bot().press();
            actor.is_pressed = self.on_press.is_some();

            if actor.is_pressed {
                shell.capture_event();
            }
        } else if is_release(event) {
            self.release(actor, is_over, shell);
        }

        if is_farewell(event) {
            actor.lose_finger();
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Botijo<Message>
where
    Message: Clone,
    Renderer: image::Renderer<Handle = Handle> + Ask,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RefCell<Part>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RefCell::new(Part::default()))
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.side().into(), self.side().into())
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.side(), self.side())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let part = tree.state.downcast_mut::<RefCell<Part>>();

        operation.custom(self.id.as_ref(), layout.bounds(), part);

        if let Some(label) = &self.options.label {
            operation.text(self.id.as_ref(), layout.bounds(), label);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let square = self.square_in(layout.bounds());
        let part = tree.state.downcast_mut::<RefCell<Part>>().get_mut();
        let cursor = part.notice(event, cursor);

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            if !square.intersects(viewport) {
                part.hide();
                return;
            }

            let actor = part.show(self.options_in(square), self.enter.as_ref());

            actor.feel(cursor, square);

            if actor.advance(*now, viewport) {
                shell.request_redraw();
            }
        } else if let Some(actor) = part.actor() {
            match event {
                Event::Mouse(_) | Event::Touch(_) => {
                    self.feel(actor, event, square, cursor, shell);
                }
                Event::Window(window::Event::Rescaled(density)) => actor.rescale(*density),
                _ => {}
            }

            // Nobody tells when the answer about the pixels comes, so any event
            // will do.
            if actor.needs_frame() {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let square = self.square_in(layout.bounds());
        let mut part = tree.state.downcast_ref::<RefCell<Part>>().borrow_mut();

        if !part.start_drawing() && square.intersects(viewport) {
            part.pose(self.options_in(square));
        }

        if let Some(actor) = part.actor() {
            actor.paint(renderer, square, style.text_color, self.scale_factor);
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.on_press.is_some() && cursor.is_over(self.square_in(layout.bounds())) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Message, Theme, Renderer> From<Botijo<Message>> for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: 'a,
    Renderer: image::Renderer<Handle = Handle> + Ask + 'a,
{
    fn from(bot: Botijo<Message>) -> Self {
        Self::new(bot)
    }
}
