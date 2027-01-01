use std::{mem, sync::Arc, time::Instant};

use botijo::{Animate, Bot, GestureSpec, Options, Portrait, Rgb};
use iced_core::{
    Color, Event, Point, Rectangle, Size,
    image::{self, Allocation, Handle, Image},
    mouse::Cursor,
    touch, window,
};

use crate::density::{Ask, Density, ask};

/// Room around the canvas for jumps, as a share of its side.
const MARGIN: f64 = 0.3;
/// After a hiccup, a bot goes on from where it was instead of jumping ahead.
const LONGEST_FRAME: f64 = 0.1;
/// What a gesture needs to take hold of a bot that nobody has seen yet.
const HEAD_START: f64 = 0.1;
/// From this many bytes on, iced sends a picture from another thread and shows
/// nothing until it gets there.
const LARGE: usize = 1 << 21;
/// Keeps the corner of a picture away from the middle of a pixel, where each
/// of its sides could be rounded its own way.
const NUDGE: f32 = 0.01;
/// The density to believe in where nobody asks for a second frame. Pixels to
/// spare look better than too few.
const PLENTY: f32 = 2.0;

/// What is left of a widget from one frame to the next.
#[derive(Default)]
pub(crate) struct Part {
    actor: Option<Actor>,
    was_seen: bool,
    /// Whether it knows what time it is in the frame that comes.
    is_on_time: bool,
    /// The pointer in the last event that told about it.
    pointer: Cursor,
}

impl Part {
    /// Takes note of an event. Returns where the pointer is, if there is one:
    /// iced goes on saying where a finger was once it has gone, and what is
    /// above the widget may keep a tap for itself. So until an event says so,
    /// the pointer is not closer than it was in the last one.
    pub(crate) fn notice(&mut self, event: &Event, cursor: Cursor) -> Cursor {
        match event {
            Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.pointer = Cursor::Unavailable;
            }
            Event::Mouse(_) | Event::Touch(_) => self.pointer = cursor,
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.is_on_time = true;

                return match self.pointer {
                    Cursor::Available(_) => cursor,
                    Cursor::Levitating(_) => cursor.levitate(),
                    Cursor::Unavailable => Cursor::Unavailable,
                };
            }
            _ => {}
        }

        cursor
    }

    /// The bot, on its way to what these options say. If this is the first
    /// time that it is seen, it comes to life and plays the gesture.
    pub(crate) fn show(
        &mut self,
        options: Options,
        enter: Option<&Arc<GestureSpec>>,
    ) -> &mut Actor {
        if !mem::replace(&mut self.was_seen, true) {
            self.actor = Some(Actor::new(options.clone(), enter));
        }

        let actor = self.actor.get_or_insert_with(|| Actor::new(options.clone(), None));

        actor.update(options);
        actor
    }

    /// Starts to draw a frame. Returns whether it knows what time it is, because
    /// some widgets draw what they have inside without telling it, such as a
    /// tooltip or the pane that someone drags.
    pub(crate) fn start_drawing(&mut self) -> bool {
        mem::take(&mut self.is_on_time)
    }

    /// Gets ready to be drawn by someone who does not tell the time. It stays as
    /// it was or, if it was not alive, still.
    pub(crate) fn pose(&mut self, options: Options) {
        // Nobody tells where the pointer goes either.
        self.pointer = Cursor::Unavailable;

        if self.actor.as_ref().is_none_or(Actor::is_still) {
            let options = options.animate(Animate::Never);
            let actor = self.actor.get_or_insert_with(|| Actor::new(options.clone(), None));

            actor.density.assume(PLENTY);
            actor.update(options);
        }
    }

    /// Forgets the bot while it is out of sight, but not the widget.
    pub(crate) fn hide(&mut self) {
        self.actor = None;
    }

    /// The bot, if it can be seen.
    pub(crate) fn actor(&mut self) -> Option<&mut Actor> {
        self.actor.as_mut()
    }
}

/// The last picture of a bot, the way iced wants it.
struct Print {
    handle: Handle,
    /// Keeps a large picture ready to be drawn.
    _hold: Option<Allocation>,
}

/// A bot on the screen, with what iced needs to paint it.
pub(crate) struct Actor {
    portrait: Portrait,
    /// Only the last one is kept. iced frees those that are not drawn any
    /// more.
    print: Option<Print>,
    /// When it last moved, while it is awake.
    clock: Option<Instant>,
    density: Density,
    /// How much of the window could be seen around it in the last frame.
    surroundings: Option<Size>,
    /// Whether the app is waiting for the end of a click.
    pub(crate) is_pressed: bool,
}

impl Actor {
    fn new(options: Options, enter: Option<&Arc<GestureSpec>>) -> Self {
        let mut portrait = Portrait::new(options).margin(MARGIN);

        if let Some(gesture) = enter {
            portrait.bot_mut().play(Arc::clone(gesture));
            portrait.advance(HEAD_START);
        }

        Self {
            portrait,
            print: None,
            clock: None,
            density: Density::default(),
            surroundings: None,
            is_pressed: false,
        }
    }

    pub(crate) fn bot(&mut self) -> &mut Bot {
        self.portrait.bot_mut()
    }

    fn is_still(&self) -> bool {
        self.portrait.bot().options().animate == Animate::Never
    }

    fn update(&mut self, options: Options) {
        // Loudness never stops changing, and this way it costs nothing.
        self.bot().set_level(options.level);
        self.bot().update(options);
    }

    /// Tells it where the pointer is. If something covers the bot, it cannot
    /// feel it, but it still sees it go by.
    pub(crate) fn feel(&mut self, cursor: Cursor, square: Rectangle) {
        let point = match cursor {
            Cursor::Available(point) => Some(point),
            Cursor::Levitating(point) => Some(point).filter(|point| !square.contains(*point)),
            Cursor::Unavailable => None,
        };

        self.bot().set_pointer(point.map(|point| from_corner(point, square)));
    }

    /// The finger that was touching the window is not there any more.
    pub(crate) fn lose_finger(&mut self) {
        self.is_pressed = false;
        self.bot().set_pointer(None);
    }

    /// The window has gone to a screen with other pixels.
    pub(crate) fn rescale(&mut self, density: f32) {
        self.density.set(density);
        self.surroundings = None;
    }

    /// Whether it has anything to do in the next frame.
    pub(crate) fn needs_frame(&self) -> bool {
        self.portrait.bot().is_awake() || self.density.is_pending()
    }

    /// Lives until now. Returns whether it needs another frame.
    pub(crate) fn advance(&mut self, now: Instant, viewport: &Rectangle) -> bool {
        let rest = self.clock.map(|then| now.saturating_duration_since(then));
        let seconds = rest.unwrap_or_default().as_secs_f64();
        let goes_on = self.portrait.advance(seconds.min(LONGEST_FRAME));

        // The pixels may have changed with the window.
        if self.surroundings.replace(viewport.size()) != Some(viewport.size()) {
            self.density.doubt();
        }

        self.density.wait();
        self.clock = goes_on.then_some(now);
        goes_on || self.density.is_pending()
    }

    /// Paints it with one pixel for each of the screen.
    pub(crate) fn paint<R>(
        &mut self,
        renderer: &mut R,
        square: Rectangle,
        text: Color,
        scale_factor: Option<f32>,
    ) where
        R: image::Renderer<Handle = Handle> + Ask,
    {
        if scale_factor.is_some() {
            self.density.settle();
        } else {
            ask(renderer, square, &self.density);
        }

        let density = scale_factor.unwrap_or_else(|| self.density.assume(1.0));
        let [red, green, blue, _] = text.into_rgba8();

        self.portrait.set_text_color(Rgb(red, green, blue));

        if let Some(picture) = self.portrait.paint((square.width * density).round() as u32) {
            let is_large = picture.premultiplied().len() >= LARGE;
            let handle = Handle::from_rgba(picture.side(), picture.side(), picture.straight());
            let hold = is_large.then(|| renderer.load_image(&handle).ok()).flatten();

            self.print = Some(Print { handle, _hold: hold });
        }

        if let Some(Print { handle, .. }) = &self.print {
            let picture = self.portrait.picture();
            let corner = (NUDGE - picture.margin() as f32) / density;
            let side = picture.side() as f32 / density;
            let frame =
                Rectangle { x: square.x + corner, y: square.y + corner, width: side, height: side };

            renderer.draw_image(Image::new(handle.clone()).snap(true), frame, frame);
        }
    }
}

/// A point of the window, in pixels from the corner of a canvas.
pub(crate) fn from_corner(point: Point, square: Rectangle) -> [f64; 2] {
    [point.x - square.x, point.y - square.y].map(f64::from)
}
