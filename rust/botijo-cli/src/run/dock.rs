use std::io::{self, Write};

use ratatui::{
    backend::{Backend, CrosstermBackend},
    buffer::Buffer,
    layout::Rect,
};

use super::watch::Damage;

const SAVE_CURSOR: &str = "\x1b7";
const RESTORE_CURSOR: &str = "\x1b8";
/// Everything between these two is shown at once.
const START_FRAME: &str = "\x1b[?2026h";
const END_FRAME: &str = "\x1b[?2026l";
/// Scrolls the whole screen again.
const SCROLL_ALL: &str = "\x1b[r";

/// Scrolls only the first rows. The cursor has to be saved before, since it goes
/// to the first one.
fn scroll(rows: u16) -> String {
    format!("\x1b[1;{rows}r")
}

/// Some rows at the bottom of the terminal that do not scroll with the rest. The
/// cursor always goes back to where the command had it.
#[derive(Debug)]
pub(super) struct Dock<W: Write> {
    output: W,
    /// Columns and rows of the whole terminal.
    size: [u16; 2],
    /// What those rows show now.
    shown: Buffer,
    damage: Damage,
}

impl<W: Write> Dock<W> {
    /// Takes the last rows of a terminal. What was there goes up.
    pub(super) fn open(output: W, size: [u16; 2], rows: u16) -> io::Result<Self> {
        let shown = Buffer::empty(Rect::new(0, 0, size[0], rows));
        let mut dock = Self { output, size, shown, damage: Damage::None };

        dock.settle()?;
        Ok(dock)
    }

    /// Goes to the last rows of a terminal that has changed.
    pub(super) fn resize(&mut self, size: [u16; 2]) -> io::Result<()> {
        self.shown = Buffer::empty(Rect { width: size[0], ..self.shown.area });
        self.size = size;
        self.settle()
    }

    fn settle(&mut self) -> io::Result<()> {
        let rows = self.shown.area.height;
        let text = [
            SAVE_CURSOR,
            SCROLL_ALL,
            RESTORE_CURSOR,
            // As many lines as needed, in case the cursor is at the bottom.
            &"\x1bD".repeat(rows.into()),
            &format!("\x1b[{rows}A"),
            SAVE_CURSOR,
            // Nothing is written yet under the cursor, unless it is an old bot.
            "\x1b[B\r\x1b[m\x1b[J",
            &scroll(self.top()),
            RESTORE_CURSOR,
        ];

        self.output.write_all(text.concat().as_bytes())?;
        self.output.flush()
    }

    /// The first of its rows.
    fn top(&self) -> u16 {
        self.size[1].saturating_sub(self.shown.area.height)
    }

    /// The place to draw on, as if it were a whole terminal.
    pub(super) fn area(&self) -> Rect {
        self.shown.area
    }

    /// Notes what the command has done to these rows, to mend them next time.
    pub(super) fn hurt(&mut self, damage: Damage) {
        self.damage = self.damage.max(damage);
    }

    pub(super) fn is_hurt(&self) -> bool {
        self.damage != Damage::None
    }

    fn clear(&self) -> String {
        let rows: Vec<String> =
            (self.top()..self.size[1]).map(|row| format!("\x1b[{};1H\x1b[2K", row + 1)).collect();

        rows.concat()
    }

    /// Changes what its rows show.
    pub(super) fn draw(&mut self, next: Buffer) -> io::Result<()> {
        let mut text = [START_FRAME, SAVE_CURSOR].concat();

        if self.damage == Damage::Loose {
            text += &scroll(self.top());
        }

        if self.is_hurt() {
            text += &["\x1b[m", &self.clear()].concat();
            self.shown = Buffer::empty(self.shown.area);
        }

        let changes = self.shown.diff(&next);

        if changes.is_empty() && !self.is_hurt() {
            return Ok(());
        }

        let top = self.top();
        let mut frame = text.into_bytes();

        CrosstermBackend::new(&mut frame)
            .draw(changes.into_iter().map(|(x, y, cell)| (x, y + top, cell)))?;
        frame.extend_from_slice([RESTORE_CURSOR, END_FRAME].concat().as_bytes());
        self.output.write_all(&frame)?;
        self.output.flush()?;
        self.shown = next;
        self.damage = Damage::None;

        Ok(())
    }
}

/// Gives the rows back, and leaves the cursor and the colours as usual, whatever
/// the command was doing with them.
impl<W: Write> Drop for Dock<W> {
    fn drop(&mut self) {
        let text =
            [SAVE_CURSOR, SCROLL_ALL, "\x1b[m", &self.clear(), RESTORE_CURSOR, "\x1b[m\x1b[?25h"];

        // If the terminal is gone, there is nothing to give back.
        let _ = self.output.write_all(text.concat().as_bytes());
        let _ = self.output.flush();
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Style;

    use super::*;

    fn said(act: impl FnOnce(&mut Dock<&mut Vec<u8>>)) -> String {
        let mut bytes = Vec::new();
        let mut dock = Dock::open(&mut bytes, [20, 10], 3).expect("it writes to memory");

        act(&mut dock);
        drop(dock);

        String::from_utf8(bytes).expect("it is text")
    }

    fn frame(text: &str) -> Buffer {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 3));

        buffer.set_string(2, 1, text, Style::new());
        buffer
    }

    #[test]
    fn should_keep_its_rows_out_of_what_scrolls_and_give_them_back() {
        let text = said(|_| {});

        assert!(text.contains("\x1b[1;7r"), "the first seven rows scroll");
        assert!(text.rfind(SCROLL_ALL) > text.find("\x1b[1;7r"), "and all of them at the end");
        assert!(text.ends_with("\x1b[m\x1b[?25h"), "the cursor and the colours are back");
    }

    #[test]
    fn should_draw_at_the_bottom_and_come_back() {
        let text = said(|dock| dock.draw(frame("hi")).expect("it writes to memory"));
        let drawn = &text[text.find(START_FRAME).expect("a frame")..];

        assert!(drawn.contains("\x1b[9;3H"), "the second of its rows is the ninth");
        assert!(drawn.contains("hi"));
        assert!(drawn.find(SAVE_CURSOR) < drawn.find("hi"));
        assert!(drawn.find("hi") < drawn.find(RESTORE_CURSOR));
    }

    #[test]
    fn should_follow_the_bottom_of_the_terminal() {
        let text = said(|dock| {
            dock.draw(frame("hi")).expect("it writes to memory");
            dock.resize([30, 15]).expect("it writes to memory");

            let mut next = Buffer::empty(dock.area());

            next.set_string(2, 1, "hi", Style::new());
            dock.draw(next).expect("it writes to memory");
        });

        assert!(text.contains("\x1b[1;12r"));
        assert!(text.contains("\x1b[9;3H") && text.contains("\x1b[14;3H"));
    }

    #[test]
    fn should_send_only_what_changes() {
        let text = said(|dock| {
            for _ in 0..3 {
                dock.draw(frame("hi")).expect("it writes to memory");
            }
        });

        assert_eq!(text.matches("hi").count(), 1);
        assert_eq!(text.matches(START_FRAME).count(), 1);
    }

    #[test]
    fn should_draw_again_what_somebody_has_cleared() {
        let text = said(|dock| {
            for damage in [Damage::None, Damage::Cleared, Damage::Loose] {
                dock.hurt(damage);
                dock.draw(frame("hi")).expect("it writes to memory");
            }
        });

        assert_eq!(text.matches("hi").count(), 3);
        assert_eq!(text.matches("\x1b[1;7r").count(), 2, "at the start and once it is loose");
    }
}
