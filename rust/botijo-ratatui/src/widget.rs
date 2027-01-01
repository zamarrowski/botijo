use botijo::{
    Rgb,
    terminal::{Blocks, CellColor, Colors, Profile},
};
use ratatui_core::{buffer::Buffer, layout::Rect, style::Color, widgets::StatefulWidget};

use crate::state::BotijoState;

/// Draws a [`BotijoState`]. It is about the terminal and not about the bot, so a
/// single one is enough for all of them.
///
/// Without more, it draws with half blocks in 24 bits of colour, which is right
/// in nearly any terminal. With the profile that
/// [`ask_terminal`](crate::ask_terminal) returns it uses the finest blocks that
/// yours can show, and the edges of the bots melt into its background.
///
/// ```
/// use botijo::terminal::Blocks;
/// use botijo_ratatui::{Botijo, BotijoState};
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::StatefulWidget};
///
/// let widget = Botijo::new().blocks(Blocks::Quadrant);
/// let area = Rect::new(0, 0, 16, 8);
/// let mut buffer = Buffer::empty(area);
/// let mut ada = BotijoState::new("ada");
///
/// widget.render(area, &mut buffer, &mut ada);
/// # assert_ne!(buffer, Buffer::empty(area));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use]
pub struct Botijo {
    profile: Profile,
    #[cfg(feature = "pixels")]
    has_pixels: bool,
}

/// The colour of a cell, if it is one that looks the same everywhere. The first
/// sixteen depend on the theme of the terminal.
fn rgb_of(color: Color, default: Option<Rgb>) -> Option<Rgb> {
    match color {
        Color::Reset => default,
        Color::Rgb(red, green, blue) => Some(Rgb(red, green, blue)),
        Color::Indexed(index) => CellColor::Indexed(index).rgb(),
        _ => None,
    }
}

fn color_of(color: CellColor) -> Color {
    match color {
        CellColor::Rgb(Rgb(red, green, blue)) => Color::Rgb(red, green, blue),
        CellColor::Indexed(index) => Color::Indexed(index),
    }
}

impl Botijo {
    /// A widget for any terminal.
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws as well as a terminal can show.
    pub fn profile(mut self, profile: Profile) -> Self {
        self.profile = profile;
        self
    }

    /// Draws with real pixels if the [profile](Self::profile) says that the
    /// terminal can show [pictures](Profile::pictures), and with blocks if not.
    ///
    /// It looks much better, above all in a few cells, and it also sends much
    /// more: from 3 to 10 kB in each frame, and twice as much if it is large and
    /// made of fabric. It needs a backend that writes what is in the cells as it
    /// is, as the one of crossterm does.
    ///
    /// The first cell of its area brings the picture. If something else is drawn
    /// over it, such as a window, do not move the bot until it is gone. Over 256
    /// pixels high, the text beside the bot in its area goes away, and only its
    /// background stays.
    #[cfg(feature = "pixels")]
    pub fn pixels(mut self, pixels: bool) -> Self {
        self.has_pixels = pixels;
        self
    }

    /// The characters to draw with.
    pub fn blocks(mut self, blocks: Blocks) -> Self {
        self.profile.blocks = blocks;
        self
    }

    /// How many colours the terminal has.
    pub fn colors(mut self, colors: Colors) -> Self {
        self.profile.colors = colors;
        self
    }

    /// The colour of the cells whose background is [`Color::Reset`], if you know
    /// it.
    pub fn background(mut self, color: impl Into<Option<Rgb>>) -> Self {
        self.profile.background = color.into();
        self
    }

    /// The colour of the text around the bots, which the eyes of those made of
    /// glass have too.
    pub fn text_color(mut self, color: impl Into<Option<Rgb>>) -> Self {
        self.profile.text = color.into();
        self
    }

    /// Where a picture goes in an area, if there has to be one.
    #[cfg(feature = "pixels")]
    fn spot_in(&self, area: Rect) -> Option<Rect> {
        let Profile { pictures, colors, .. } = self.profile;
        let can = self.has_pixels && pictures && colors == Colors::True && !area.is_empty();

        if can { crate::pixels::spot_in(area, &self.profile) } else { None }
    }
}

impl StatefulWidget for &Botijo {
    type State = BotijoState;

    fn render(self, area: Rect, buffer: &mut Buffer, state: &mut BotijoState) {
        let area = area.intersection(buffer.area);

        #[cfg(feature = "pixels")]
        if let Some(spot) = self.spot_in(area) {
            return state.draw_pixels(&self.profile, [area, spot], buffer);
        }

        let default = self.profile.background;
        let cells = state.paint(&self.profile, area, |column, row| {
            rgb_of(buffer[(area.x + column, area.y + row)].bg, default)
        });

        for (row, line) in area.rows().zip(cells.lines()) {
            let drawn = row.columns().zip(line).filter(|(_, cell)| !cell.is_empty());

            for (place, cell) in drawn {
                let target = &mut buffer[(place.x, place.y)];
                let background = cell.background.map_or(target.bg, color_of);

                target.reset();
                target.set_char(cell.symbol).set_bg(background);
                target.set_fg(cell.color.map_or(Color::Reset, color_of));
            }
        }
    }
}

impl StatefulWidget for Botijo {
    type State = BotijoState;

    fn render(self, area: Rect, buffer: &mut Buffer, state: &mut BotijoState) {
        (&self).render(area, buffer, state);
    }
}
