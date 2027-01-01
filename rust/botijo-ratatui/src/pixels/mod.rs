//! Real pictures among the text, with the placeholders of the graphics protocol
//! of Kitty: <https://sw.kovidgoyal.net/kitty/graphics-protocol>.

mod kitty;
mod palette;
mod png;

use std::num::NonZeroU16;

use botijo::{
    Finish,
    terminal::{Pixels, Profile},
};
use ratatui_core::{
    buffer::{Buffer, Cell, CellDiffOption, CellWidth},
    layout::{Position, Rect, Size},
    style::Color,
};

use self::{
    kitty::{Id, PLACEHOLDER},
    palette::Palette,
};

/// The picture of a bot that the terminal has. The next one takes its place when
/// it fits in a single message. A larger one would leave a hole until all of it
/// arrives, so it goes to a second picture, and the two of them take turns.
#[derive(Debug)]
pub(crate) struct Pictures {
    ids: [Id; 2],
    turn: usize,
    palette: Palette,
    shown: Option<Shown>,
}

#[derive(Debug)]
struct Shown {
    pixels: Pixels,
    cells: Size,
    profile: Profile,
    /// What the terminal has to read to know the picture.
    message: String,
    /// Whether there is something in each of its cells.
    filled: Vec<bool>,
}

/// The pixels of a cell in a terminal that does not say it.
const CELL: [u16; 2] = [10, 20];

/// How much wider and higher than the bot its picture is, so that it has room to
/// sway and to jump. Beyond that it would send air.
const ROOM: [f64; 2] = [1.4, 2.0];

/// How many colours the picture of a bot can have. The threads and the hair of
/// fabrics hide that there are a few, and would weigh twice as much with more.
fn colors_for(finish: Finish) -> usize {
    match finish {
        Finish::Plush | Finish::Crochet | Finish::Fuzz => 48,
        _ => 256,
    }
}

/// The part in the middle of `length` that is as long as `most`, if it is longer.
fn middle(start: u16, length: u16, most: f64) -> (u16, u16) {
    let spare = f64::from(length) - most;
    let cut = if spare > 0.0 { (spare / 2.0) as u16 } else { 0 };

    (start + cut, length - cut * 2)
}

/// The part of an area that the picture of a bot takes. It is nothing if it has
/// more cells than the terminal can count.
pub(crate) fn spot_in(area: Rect, profile: &Profile) -> Option<Rect> {
    let [wide, high] = profile.cell_size.unwrap_or(CELL).map(f64::from);
    let side = (f64::from(area.width) * wide).min(f64::from(area.height) * high);
    let (x, width) = middle(area.x, area.width, side * ROOM[0] / wide);
    let (y, height) = middle(area.y, area.height, side * ROOM[1] / high);

    (width.max(height) <= kitty::MOST).then_some(Rect { x, y, width, height })
}

/// Which cells of a terminal have something of a picture that fills all of them.
fn filled_cells(pixels: &Pixels, cells: Size, profile: &Profile) -> Vec<bool> {
    let [width, height] = pixels.size();
    let [columns, rows] = [cells.width, cells.height].map(usize::from);
    let mut filled = vec![false; columns * rows];

    for (y, line) in pixels.premultiplied().chunks_exact(width.max(1)).enumerate() {
        let row = &mut filled[y * rows / height * columns..][..columns];

        for (x, pixel) in line.iter().enumerate() {
            row[x * columns / width] |= pixel[3] > 0;
        }
    }

    // Some terminals show the cells of each row from a whole pixel on. If it has
    // to grow to fill them, its rows only match if all of them start together.
    if height < rows * usize::from(profile.cell_size.unwrap_or(CELL)[1]) {
        for row in filled.chunks_mut(columns.max(1)) {
            row.fill(row.contains(&true));
        }
    }

    filled
}

/// Changes what a cell has, but not what is behind it.
fn fill(cell: &mut Cell, symbol: &str, color: u8) {
    let background = cell.bg;

    cell.reset();
    cell.set_symbol(symbol).set_fg(Color::Indexed(color)).set_bg(background);
}

impl Pictures {
    /// Gets ready to show the picture of a bot in that many cells. If it is the one
    /// that is there already, there is nothing to send.
    pub(crate) fn take(&mut self, pixels: &Pixels, finish: Finish, cells: Size, profile: &Profile) {
        let is_there = self.shown.as_ref().is_some_and(|shown| {
            shown.cells == cells && shown.profile == *profile && shown.pixels == *pixels
        });

        if is_there {
            return;
        }

        let places = self.palette.places_of(pixels.premultiplied(), colors_for(finish));

        // Writing to memory does not fail. If it did, the last one would stay.
        let Ok(file) = png::png_of(pixels.size(), self.palette.colors(), &places) else { return };
        let message = |id| kitty::message(id, [cells.width, cells.height], &file, profile.tmux);
        let (mut text, is_whole) = message(self.ids[self.turn]);

        if !is_whole {
            self.turn = 1 - self.turn;
            (text, _) = message(self.ids[self.turn]);
        }

        self.shown = Some(Shown {
            filled: filled_cells(pixels, cells, profile),
            pixels: pixels.clone(),
            cells,
            profile: profile.clone(),
            message: text,
        });
    }

    /// Puts the picture in the cells of its spot, and what the terminal has to
    /// know before it in the first one.
    pub(crate) fn draw(&self, spot: Rect, buffer: &mut Buffer) {
        let Some(shown) = &self.shown else { return };
        let id = self.ids[self.turn];
        let mut is_after_another = false;
        // The first of some cells in a row says which piece it is. The rest follow.
        let symbol_of = |at: Position, is_next: bool| {
            if is_next { PLACEHOLDER.into() } else { id.symbol(at.y - spot.y, at.x - spot.x) }
        };

        for (at, is_filled) in spot.positions().zip(&shown.filled) {
            if *is_filled {
                let symbol = symbol_of(at, is_after_another && at.x > spot.x);

                fill(&mut buffer[at], &symbol, id.color);
            }

            is_after_another = *is_filled;
        }

        let first = &mut buffer[Position::new(spot.x, spot.y)];
        let width = NonZeroU16::new(first.cell_width()).unwrap_or(NonZeroU16::MIN);
        let symbol = shown.message.clone() + first.symbol();

        first.set_symbol(&symbol).set_diff_option(CellDiffOption::ForcedWidth(width));
    }
}

impl Default for Pictures {
    fn default() -> Self {
        Self { ids: [Id::new(), Id::new()], turn: 0, palette: Palette::default(), shown: None }
    }
}

/// A copy of a bot needs pictures of its own.
impl Clone for Pictures {
    fn clone(&self) -> Self {
        Self::default()
    }
}
