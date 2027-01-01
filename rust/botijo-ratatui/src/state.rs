use std::{sync::Arc, time::Duration};

use botijo::{
    Bot, GestureSpec, Options, Rgb,
    terminal::{CellPainter, Cells, Profile},
};
use ratatui_core::layout::{Position, Rect};
#[cfg(feature = "pixels")]
use ratatui_core::{buffer::Buffer, layout::Size};

#[cfg(feature = "pixels")]
use crate::pixels::Pictures;

/// A bot that is alive, to keep between one frame and the next.
///
/// ```
/// use std::time::Duration;
///
/// use botijo::{Gesture, Options, State};
/// use botijo_ratatui::BotijoState;
///
/// let mut ada = BotijoState::new(Options::new("ada").state(State::Thinking));
///
/// // In each turn of your loop:
/// ada.advance(Duration::from_millis(33));
///
/// // And when something happens:
/// ada.update(Options::new("ada").state(State::Success));
/// ada.play(Gesture::Nod);
/// ```
#[derive(Clone, Debug)]
pub struct BotijoState {
    bot: Bot,
    painter: CellPainter,
    profile: Profile,
    /// Where it was drawn the last time.
    area: Rect,
    /// The part of it that was painted.
    spot: Rect,
    pointer: Option<Position>,
    target: Option<Position>,
    #[cfg(feature = "pixels")]
    pictures: Pictures,
}

impl BotijoState {
    /// Brings a bot to life. Its [`size`](Options::size) does not matter, since
    /// it follows from the area where it is drawn.
    pub fn new(options: impl Into<Options>) -> Self {
        let profile = Profile::default();

        Self {
            bot: Bot::new(options),
            painter: CellPainter::new().profile(&profile),
            profile,
            area: Rect::ZERO,
            spot: Rect::ZERO,
            pointer: None,
            target: None,
            #[cfg(feature = "pixels")]
            pictures: Pictures::default(),
        }
    }

    /// What it was last asked to be.
    pub fn options(&self) -> &Options {
        self.bot.options()
    }

    /// Gives it new options. It finds its own way to its new look.
    pub fn update(&mut self, options: impl Into<Options>) {
        let size = self.options().size;

        self.bot.update(options.into().size(size));
    }

    /// Performs a one-off gesture on top of what it is doing.
    pub fn play(&mut self, gesture: impl Into<Arc<GestureSpec>>) {
        self.bot.play(gesture);
    }

    /// Tells it how loud it is around it, from 0 to 1. It drives `speaking` and
    /// `listening`. A [`Meter`](botijo::Meter) turns sound into levels.
    pub fn set_level(&mut self, level: impl Into<Option<f64>>) {
        self.bot.set_level(level);
    }

    /// Lets some time pass: what went by since the last call. Returns whether
    /// there is anything new to draw.
    pub fn advance(&mut self, elapsed: Duration) -> bool {
        if self.bot.is_awake() {
            self.bot.advance(elapsed.as_secs_f64());
        }

        !self.painter.shows(&self.bot.drawing())
    }

    /// Whether it has something to do. If not, there is no need to
    /// [`advance`](Self::advance) it until something else happens.
    pub fn is_awake(&self) -> bool {
        self.bot.is_awake()
    }

    /// Looks at a cell of the screen from now on, such as the one of the cursor.
    /// `None` lets go.
    pub fn look_at(&mut self, cell: impl Into<Option<Position>>) {
        self.target = cell.into();
        self.aim();
    }

    /// Tells it where the pointer of the mouse is, as its events say, or that it
    /// is gone. It matters to a bot that has `interactive`, `follow` or
    /// [`Animate::Hover`](botijo::Animate::Hover).
    pub fn set_pointer(&mut self, cell: impl Into<Option<Position>>) {
        self.pointer = cell.into();
        self.aim();
    }

    /// Tells it that a button of the mouse is down. Only an `interactive` bot
    /// under the pointer cares.
    pub fn press(&mut self) {
        self.bot.press();
    }

    /// Tells it that the button is up again.
    pub fn release(&mut self) {
        self.bot.release();
    }

    /// Where it was drawn the last time. It is empty until then.
    pub fn area(&self) -> Rect {
        self.area
    }

    /// Draws the bot for a terminal like that in an area of the screen. `ground`
    /// is the colour behind one of its cells.
    pub(crate) fn paint(
        &mut self,
        profile: &Profile,
        area: Rect,
        ground: impl Fn(u16, u16) -> Option<Rgb>,
    ) -> &Cells {
        let has_moved = self.move_to(profile, [area, area], CellPainter::size_in);

        self.painter.paint_over(&self.bot.drawing(), area.width, area.height, ground);

        if has_moved {
            self.aim();
        }

        self.painter.cells()
    }

    /// The same with real pixels, in a part of an area.
    #[cfg(feature = "pixels")]
    pub(crate) fn draw_pixels(
        &mut self,
        profile: &Profile,
        [area, spot]: [Rect; 2],
        buffer: &mut Buffer,
    ) {
        let has_moved = self.move_to(profile, [area, spot], CellPainter::pixel_size_in);
        let drawing = self.bot.drawing();
        let pixels = self.painter.pixels(&drawing, spot.width, spot.height);

        self.pictures.take(pixels, drawing.finish(), Size::from(spot), profile);
        self.pictures.draw(spot, buffer);

        if has_moved {
            self.aim();
        }
    }

    /// Gets ready to be drawn in a part of an area, with the size that it has
    /// there. Tells whether it was in another place: the same cell of the screen
    /// is now at another point of the bot.
    fn move_to(
        &mut self,
        profile: &Profile,
        [area, spot]: [Rect; 2],
        size_in: fn(&CellPainter, u16, u16) -> f64,
    ) -> bool {
        if self.profile != *profile {
            self.painter = CellPainter::new().profile(profile);
            self.profile = profile.clone();
        }

        let size = size_in(&self.painter, spot.width, spot.height);
        let has_moved = self.spot != spot;

        if self.options().size != size {
            self.bot.update(self.options().clone().size(size));
        }

        self.area = area;
        self.spot = spot;
        has_moved
    }

    /// Points the bot at what it has to look at, once it is known where it is.
    fn aim(&mut self) {
        if self.spot.is_empty() {
            return;
        }

        let size = self.options().size;
        let point_of = |cell: Position| {
            let [column, row] = [(cell.x, self.spot.x), (cell.y, self.spot.y)]
                .map(|(at, start)| f64::from(at) - f64::from(start) + 0.5);

            self.painter.point_at([column, row], size)
        };
        let [pointer, target] = [self.pointer, self.target].map(|cell| cell.map(point_of));

        self.bot.set_pointer(pointer);

        if target.is_some() || self.target.is_none() {
            self.bot.look_at(target);
        }
    }
}
