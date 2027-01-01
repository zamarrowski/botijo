use std::{sync::Arc, time::Instant};

use botijo::{Bot, GestureSpec, Options, Portrait, Rgb};
use iced_core::{
    Color, Point, Rectangle, Size,
    image::{self, Allocation, Handle, Image},
    mouse::Cursor,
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

/// What is left of a widget from one frame to the next.
#[derive(Default)]
pub(crate) struct Part {
    actor: Option<Actor>,
    was_seen: bool,
}

impl Part {
    /// The bot, on its way to what these options say. If this is the first
    /// time that it is seen, it comes to life and plays the gesture.
    pub(crate) fn show(
        &mut self,
        options: Options,
        enter: Option<&Arc<GestureSpec>>,
    ) -> &mut Actor {
        let enter = enter.filter(|_| !self.was_seen);
        let actor = self.actor.get_or_insert_with(|| Actor::new(options.clone(), enter));

        self.was_seen = true;
        actor.update(options);
        actor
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
    /// Whether the pointer was a finger that has gone. iced goes on saying
    /// where it was.
    pub(crate) is_finger_gone: bool,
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
            is_finger_gone: false,
            is_pressed: false,
        }
    }

    pub(crate) fn bot(&mut self) -> &mut Bot {
        self.portrait.bot_mut()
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
            _ if self.is_finger_gone => None,
            Cursor::Available(point) => Some(point),
            Cursor::Levitating(point) => Some(point).filter(|point| !square.contains(*point)),
            Cursor::Unavailable => None,
        };

        self.bot().set_pointer(point.map(|point| from_corner(point, square)));
    }

    /// The finger that was touching the window is not there any more.
    pub(crate) fn lose_finger(&mut self) {
        self.is_finger_gone = true;
        self.is_pressed = false;
        self.bot().set_pointer(None);
    }

    /// The window has gone to a screen with other pixels.
    pub(crate) fn rescale(&mut self, density: f32) {
        self.density.set(density);
        self.surroundings = None;
    }

    /// Lives until now. Returns whether it needs another frame.
    pub(crate) fn advance(&mut self, now: Instant, viewport: &Rectangle) -> bool {
        let rest = self.clock.map(|then| now.saturating_duration_since(then));
        let seconds = rest.unwrap_or_default().as_secs_f64();
        let goes_on = self.portrait.advance(seconds.min(LONGEST_FRAME));
        // The pixels may have changed with the window, and it is only known
        // once a frame has been drawn.
        let is_elsewhere = self.surroundings.replace(viewport.size()) != Some(viewport.size());

        self.clock = goes_on.then_some(now);
        goes_on || is_elsewhere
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
        if scale_factor.is_none() {
            ask(renderer, square, &self.density);
        }

        let density = scale_factor.or_else(|| self.density.get()).unwrap_or(1.0);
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
