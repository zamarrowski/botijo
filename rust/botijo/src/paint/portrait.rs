use super::{painter::Painter, picture::Picture};
use crate::{core::color::Rgb, drawing::Drawing, engine::Bot, options::Options};

/// Nobody sees a point that moves less than this, in pixels.
const VISIBLE: f64 = 0.2;

/// A living bot and its picture, for whoever has a place to put pixels. It is
/// only painted again when there is something new to see.
///
/// ```
/// use botijo::{Options, Portrait, State};
///
/// let mut portrait = Portrait::new(Options::new("ada").state(State::Thinking));
///
/// // Each frame, let time pass. Ask for another one while it returns `true`.
/// let goes_on = portrait.advance(1.0 / 60.0);
///
/// // Then paint it with as many pixels as it takes on the screen.
/// if let Some(picture) = portrait.paint(192) {
///     // It has changed: send `picture.premultiplied()` to the screen.
///     assert_eq!(picture.side(), 192);
/// }
/// # assert!(goes_on);
/// ```
#[derive(Clone, Debug)]
pub struct Portrait {
    bot: Bot,
    painter: Painter,
    /// What the picture shows, and how many pixels its canvas has.
    shown: Option<(Drawing, u32)>,
}

impl Portrait {
    /// Brings a bot to life. Nothing is painted yet.
    pub fn new(options: impl Into<Options>) -> Self {
        Self { bot: Bot::new(options), painter: Painter::new(), shown: None }
    }

    /// Leaves room around the canvas, as [`Painter::margin`] does.
    pub fn margin(mut self, share: f64) -> Self {
        self.painter = self.painter.margin(share);
        self.shown = None;
        self
    }

    /// The bot, to ask about it.
    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    /// The bot, to tell it what goes on.
    pub fn bot_mut(&mut self) -> &mut Bot {
        &mut self.bot
    }

    /// The colour of the text around the bot, which the eyes of a bot of glass
    /// have too. It can change at any time, as themes do.
    pub fn set_text_color(&mut self, color: impl Into<Rgb>) {
        if self.painter.set_text_color(color) {
            self.shown = None;
        }
    }

    /// Lets some seconds pass. Returns whether the bot has anything left to
    /// do. If not, there is no need to call it until something else happens.
    pub fn advance(&mut self, seconds: f64) -> bool {
        self.bot.is_awake() && self.bot.advance(seconds)
    }

    /// Paints the bot on a canvas that is that many pixels wide and high.
    /// Returns its picture, or nothing when the last one is still good.
    pub fn paint(&mut self, size: u32) -> Option<&Picture> {
        let drawing = self.bot.drawing();
        let is_same = self.shown.as_ref().is_some_and(|(shown, last)| {
            *last == size && drawing.drift(shown) * f64::from(size) / 100.0 < VISIBLE
        });

        if is_same {
            return None;
        }

        self.painter.paint(&drawing, size);
        self.shown = Some((drawing, size));

        Some(self.painter.picture())
    }

    /// The last picture that was painted. It is empty until there is one.
    pub fn picture(&self) -> &Picture {
        self.painter.picture()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::colors::Color,
        motion::gestures::Gesture,
        options::{Animate, Options},
    };

    fn calm() -> Portrait {
        Portrait::new(Options::new("ada").animate(Animate::Hover))
    }

    #[test]
    fn should_only_paint_what_has_changed() {
        let mut portrait = calm();

        assert!(portrait.paint(64).is_some());
        assert!(portrait.paint(64).is_none());
        assert!(portrait.paint(128).is_some());
        assert_eq!(portrait.picture().side(), 128);
    }

    #[test]
    fn should_paint_again_while_it_moves_and_then_rest() {
        let mut portrait = calm();

        portrait.paint(64);
        assert!(!portrait.advance(0.1));

        portrait.bot_mut().play(Gesture::Hop);

        assert!(portrait.advance(0.1));
        assert!(portrait.paint(64).is_some());

        while portrait.advance(0.1) {}

        portrait.paint(64);
        assert!(portrait.paint(64).is_none());
    }

    #[test]
    fn should_paint_again_when_the_text_changes_colour() {
        let mut portrait = calm();

        portrait.paint(64);
        portrait.set_text_color(Color::Milk);
        assert!(portrait.paint(64).is_some());

        portrait.set_text_color(Color::Milk);
        assert!(portrait.paint(64).is_none());
    }
}
