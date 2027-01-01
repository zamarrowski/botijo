use std::fmt::{self, Write};

use super::colors::CellColor;

/// A character and its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    /// What to write.
    pub symbol: char,
    /// Its colour. Without one, it is that of the text.
    pub color: Option<CellColor>,
    /// The colour behind it. Without one, whatever was there has to stay.
    pub background: Option<CellColor>,
}

impl Cell {
    /// A cell with nothing of the bot in it.
    pub const EMPTY: Self = Self { symbol: ' ', color: None, background: None };

    /// Whether there is nothing of the bot in it.
    pub fn is_empty(&self) -> bool {
        self.symbol == ' ' && self.background.is_none()
    }

    /// Whether nobody would notice if one took the place of the other.
    pub(super) fn looks_like(&self, other: &Self) -> bool {
        self.symbol == other.symbol
            && is_close(self.color, other.color)
            && is_close(self.background, other.background)
    }
}

/// How much a channel can change before it is worth telling the terminal.
const SUBTLE: u8 = 3;

fn is_close(one: Option<CellColor>, other: Option<CellColor>) -> bool {
    match (one, other) {
        (Some(CellColor::Rgb(one)), Some(CellColor::Rgb(other))) => {
            let channels = [(one.0, other.0), (one.1, other.1), (one.2, other.2)];

            channels.iter().all(|(one, other)| one.abs_diff(*other) <= SUBTLE)
        }
        _ => one == other,
    }
}

/// A bot made of characters. Go through its [`lines`](Self::lines) to put it
/// wherever you want, or print it as it is: it writes its colours too and
/// clears them at the end of each line, so it can go next to any text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cells {
    pub(super) columns: usize,
    pub(super) cells: Vec<Cell>,
}

impl Cells {
    /// How many characters wide it is.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// How many lines it takes.
    pub fn rows(&self) -> usize {
        self.cells.len().checked_div(self.columns).unwrap_or(0)
    }

    /// Puts new cells in the place of the old ones. Those that look the same are
    /// left as they were, so there is less to send to the terminal.
    pub(super) fn replace(&mut self, columns: usize, cells: Vec<Cell>) {
        if (self.columns, self.cells.len()) != (columns, cells.len()) {
            *self = Self { columns, cells };
            return;
        }

        for (new, old) in cells.iter().zip(&mut self.cells) {
            if !new.looks_like(old) {
                *old = *new;
            }
        }
    }

    /// Its cells, line by line.
    pub fn lines(&self) -> impl ExactSizeIterator<Item = &[Cell]> {
        self.cells.chunks_exact(self.columns.max(1))
    }
}

/// The numbers that turn a colour on, for the text or for what is behind it.
struct Code {
    color: Option<CellColor>,
    is_behind: bool,
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let base = if self.is_behind { 40 } else { 30 };

        match self.color {
            None => write!(f, "{}", base + 9),
            Some(CellColor::Rgb(color)) => {
                write!(f, "{};2;{};{};{}", base + 8, color.0, color.1, color.2)
            }
            Some(CellColor::Indexed(index @ 0..8)) => write!(f, "{}", base + index),
            Some(CellColor::Indexed(index @ 8..16)) => write!(f, "{}", base + 52 + index),
            Some(CellColor::Indexed(index)) => write!(f, "{};5;{index}", base + 8),
        }
    }
}

/// Writes cells one after another, and only the colours that change.
#[derive(Debug, Default)]
pub(crate) struct Pen {
    color: Option<CellColor>,
    background: Option<CellColor>,
}

impl Pen {
    /// Writes a cell, and before it the colours that it needs.
    pub(crate) fn write(&mut self, f: &mut impl Write, cell: &Cell) -> fmt::Result {
        // The colour of a space does not show.
        let color = if cell.symbol == ' ' { self.color } else { cell.color };
        let text = (color != self.color).then_some(Code { color, is_behind: false });
        let behind = (cell.background != self.background)
            .then_some(Code { color: cell.background, is_behind: true });

        match (text, behind) {
            (Some(text), Some(behind)) => write!(f, "\x1b[{text};{behind}m")?,
            (Some(code), None) | (None, Some(code)) => write!(f, "\x1b[{code}m")?,
            (None, None) => {}
        }

        self.color = color;
        self.background = cell.background;
        f.write_char(cell.symbol)
    }

    /// Goes back to the colours of the terminal.
    pub(crate) fn lift(&mut self, f: &mut impl Write) -> fmt::Result {
        if self.color.take().is_some() | self.background.take().is_some() {
            f.write_str("\x1b[m")?;
        }

        Ok(())
    }
}

impl fmt::Display for Cells {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut pen = Pen::default();

        for line in self.lines() {
            for cell in line {
                pen.write(f, cell)?;
            }

            pen.lift(f)?;
            f.write_char('\n')?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::color::Rgb;

    const MINT: CellColor = CellColor::Rgb(Rgb(1, 2, 3));

    fn cells(columns: usize, cells: &[Cell]) -> Cells {
        Cells { columns, cells: cells.to_vec() }
    }

    fn half(color: CellColor, background: impl Into<Option<CellColor>>) -> Cell {
        Cell { symbol: '▀', color: Some(color), background: background.into() }
    }

    #[test]
    fn should_only_write_the_colours_that_change() {
        let blue = CellColor::Indexed(4);
        let text = cells(3, &[half(MINT, blue), half(MINT, blue), half(MINT, None)]).to_string();

        assert_eq!(text, "\x1b[38;2;1;2;3;44m▀▀\x1b[49m▀\x1b[m\n");
    }

    #[test]
    fn should_end_each_line_as_it_began() {
        let text = cells(1, &[half(MINT, None), Cell::EMPTY]).to_string();

        assert_eq!(text, "\x1b[38;2;1;2;3m▀\x1b[m\n \n");
    }

    #[test]
    fn should_write_each_kind_of_colour() {
        let codes = [(3, "33"), (11, "93"), (208, "38;5;208")];

        for (index, code) in codes {
            let text = cells(1, &[half(CellColor::Indexed(index), None)]).to_string();

            assert_eq!(text, format!("\x1b[{code}m▀\x1b[m\n"));
        }

        let behind = half(CellColor::Indexed(0), CellColor::Indexed(15));

        assert_eq!(cells(1, &[behind]).to_string(), "\x1b[30;107m▀\x1b[m\n");
    }

    #[test]
    fn should_be_empty_when_there_is_no_room() {
        let nothing = Cells::default();

        assert_eq!((nothing.columns(), nothing.rows(), nothing.lines().len()), (0, 0, 0));
        assert_eq!(nothing.to_string(), "");
    }
}
