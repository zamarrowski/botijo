use std::mem;

/// What a command has done to the rows that are not its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Damage {
    #[default]
    None,
    /// What they showed is gone.
    Cleared,
    /// They also scroll again with the rest.
    Loose,
}

/// Longer parameters than these are not for us.
const LONGEST: usize = 32;
/// How much of a line is kept to be shown. No terminal is wider.
const LINE: usize = 1000;

/// Follows what a command prints to its terminal, to know when something else
/// can be drawn without breaking it, and what it does to the screen.
#[derive(Debug, Default)]
pub(super) struct Watch {
    place: Place,
    /// What comes after `ESC [`, up to the letter that ends it.
    params: Vec<u8>,
    cursor: Cursor,
    damage: Damage,
    /// The line that it is writing, and the last one that had something.
    line: Vec<u8>,
    last: Vec<u8>,
}

/// Inside of what the last byte has left us.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
    /// Of nothing.
    #[default]
    Rest,
    /// Of a letter of several bytes that lacks some.
    Letter(u8),
    /// After an `ESC`.
    Escape,
    /// After `ESC [`.
    Sequence,
    /// Of a text for the terminal, such as its title.
    Text,
}

/// Terminals remember only one place for the cursor, and we need it to draw. If
/// the command uses it, its place has to be respected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Cursor {
    #[default]
    Free,
    /// Saved once. It may come back to that place any number of times.
    Saved,
    /// Saved each time that it is needed. In between, nobody needs it.
    Borrowed,
    Returned,
}

/// Whether something is written after the `;`.
fn has_last(params: &[u8]) -> bool {
    params.split(|byte| *byte == b';').nth(1).is_some_and(|last| !last.is_empty())
}

/// Whether a mode goes to the other screen of the terminal and back.
fn is_screen(mode: &[u8]) -> bool {
    matches!(mode, b"47" | b"1047" | b"1049")
}

impl Watch {
    /// Reads some more of what the command prints.
    pub(super) fn read(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.place = self.step(*byte);
        }
    }

    /// Whether the cursor can go somewhere else for a moment and come back.
    pub(super) fn is_free(&self) -> bool {
        self.place == Place::Rest && matches!(self.cursor, Cursor::Free | Cursor::Returned)
    }

    /// The same if the command never ends what it has left by half.
    pub(super) fn is_free_at_last(&self) -> bool {
        matches!(self.cursor, Cursor::Free | Cursor::Returned)
    }

    /// What it has done to the rest of the screen since the last time.
    pub(super) fn take_damage(&mut self) -> Damage {
        mem::take(&mut self.damage)
    }

    /// Whether the next letter would be the first one of a line.
    pub(super) fn is_line_start(&self) -> bool {
        self.line.is_empty()
    }

    /// The last line with something to read.
    pub(super) fn last_line(&self) -> String {
        let has_text = |line: &[u8]| line.iter().any(|byte| !byte.is_ascii_whitespace());
        let line = if has_text(&self.line) { &self.line } else { &self.last };

        String::from_utf8_lossy(line).trim().to_owned()
    }

    fn step(&mut self, byte: u8) -> Place {
        match self.place {
            Place::Letter(left) if byte & 0xc0 == 0x80 => {
                self.note(byte);

                if left > 1 { Place::Letter(left - 1) } else { Place::Rest }
            }
            // A letter that never ends is over when another one starts.
            Place::Rest | Place::Letter(_) => self.write(byte),
            Place::Escape => self.escape(byte),
            Place::Sequence => self.sequence(byte),
            Place::Text => match byte {
                0x07 => Place::Rest,
                // It ends with `ESC \`, or something else starts.
                0x1b => Place::Escape,
                _ => Place::Text,
            },
        }
    }

    fn write(&mut self, byte: u8) -> Place {
        match byte {
            0x1b => return Place::Escape,
            b'\n' | b'\r' => {
                if self.line.iter().any(|byte| !byte.is_ascii_whitespace()) {
                    mem::swap(&mut self.last, &mut self.line);
                }

                self.line.clear();
            }
            b'\t' => self.note(b' '),
            0x08 => {
                self.line.pop();
            }
            0..0x20 | 0x7f => {}
            _ => self.note(byte),
        }

        match byte {
            0xc2..=0xdf => Place::Letter(1),
            0xe0..=0xef => Place::Letter(2),
            0xf0..=0xf4 => Place::Letter(3),
            _ => Place::Rest,
        }
    }

    fn note(&mut self, byte: u8) {
        if self.line.len() < LINE {
            self.line.push(byte);
        }
    }

    fn escape(&mut self, byte: u8) -> Place {
        match byte {
            b'[' => {
                self.params.clear();
                return Place::Sequence;
            }
            b']' | b'P' | b'X' | b'^' | b'_' => return Place::Text,
            // Letters in between, such as the one that chooses a character set.
            0x1b | 0x20..=0x2f => return Place::Escape,
            b'7' => self.save(),
            b'8' => self.come_back(),
            b'c' => self.damage = Damage::Loose,
            _ => {}
        }

        Place::Rest
    }

    fn sequence(&mut self, byte: u8) -> Place {
        match byte {
            0x1b => Place::Escape,
            0x40..=0x7e => {
                self.act(byte);
                Place::Rest
            }
            _ => {
                if self.params.len() < LONGEST {
                    self.params.push(byte);
                }

                Place::Sequence
            }
        }
    }

    /// Notes what a whole sequence does.
    fn act(&mut self, letter: u8) {
        match (self.params.as_slice(), letter) {
            ([], b's') => self.save(),
            ([], b'u') => self.come_back(),
            // Clearing what is under the cursor, or everything.
            (b"" | b"0" | b"2", b'J') => self.damage = self.damage.max(Damage::Cleared),
            (b"!", b'p') => self.damage = Damage::Loose,
            // Without a last row, everything scrolls. With one, it is within the
            // rows that the command has.
            (rows, b'r') if !rows.starts_with(b"?") && !has_last(rows) => {
                self.damage = Damage::Loose;
            }
            ([b'?', modes @ ..], b'h' | b'l')
                if modes.split(|byte| *byte == b';').any(is_screen) =>
            {
                self.damage = Damage::Loose;
            }
            _ => {}
        }
    }

    fn save(&mut self) {
        self.cursor = match self.cursor {
            Cursor::Free => Cursor::Saved,
            _ => Cursor::Borrowed,
        };
    }

    fn come_back(&mut self) {
        if self.cursor == Cursor::Borrowed {
            self.cursor = Cursor::Returned;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(text: &str) -> Watch {
        let mut watch = Watch::default();

        watch.read(text.as_bytes());
        watch
    }

    #[test]
    fn should_wait_for_the_end_of_what_is_left_by_half() {
        for whole in [
            "ñ",
            "€",
            "🦀",
            "\x1b[38;2;1;2;3m",
            "\x1b]0;a title\x07",
            "\x1b]8;;https://x.y\x1b\\",
            "\x1b(B",
            "\x1b[?2026h",
        ] {
            let bytes = whole.as_bytes();
            let mut watch = Watch::default();

            for byte in &bytes[..bytes.len() - 1] {
                watch.read(&[*byte]);
                assert!(!watch.is_free(), "{whole:?} is not over");
            }

            watch.read(&bytes[bytes.len() - 1..]);
            assert!(watch.is_free(), "{whole:?} is over");
        }
    }

    #[test]
    fn should_survive_broken_text() {
        let mut watch = Watch::default();

        watch.read(&[0xe2, b'a', 0xff, 0x80, 0xf0, 0x1b, b'[', b'm']);
        assert!(watch.is_free());
        watch.read(&(0..=255).collect::<Vec<u8>>().repeat(20));
        watch.last_line();
    }

    #[test]
    fn should_know_what_happens_to_the_rest_of_the_screen() {
        for text in ["\x1b[2J", "\x1b[J", "\x1b[0J"] {
            assert_eq!(after(text).take_damage(), Damage::Cleared, "{text:?}");
        }

        for text in ["\x1bc", "\x1b[!p", "\x1b[r", "\x1b[;r", "\x1b[?1049h", "\x1b[?25;1049l"] {
            assert_eq!(after(text).take_damage(), Damage::Loose, "{text:?}");
        }

        for text in
            ["\x1b[1J", "\x1b[K", "\x1b[3J", "\x1b[?25l", "\x1b[?1;2r", "\x1b[1;20r", "hello"]
        {
            assert_eq!(after(text).take_damage(), Damage::None, "{text:?}");
        }

        assert_eq!(after("\x1b[r\x1b[2J").take_damage(), Damage::Loose);
    }

    #[test]
    fn should_leave_the_cursor_to_whoever_saves_it() {
        assert!(!after("\x1b7").is_free());
        // It may come back again, and then it would find our place.
        assert!(!after("\x1b7one\x1b8two\x1b8").is_free());
        assert!(!after("\x1b[sone\x1b[u").is_free());
    }

    #[test]
    fn should_take_turns_with_whoever_saves_it_each_time() {
        assert!(after("\x1b7one\x1b8\x1b7two\x1b8").is_free());
        assert!(!after("\x1b7one\x1b8\x1b7two").is_free());
        assert!(after("\x1b[>1u\x1b[?u").is_free(), "that is about the keyboard");
    }

    #[test]
    fn should_keep_the_last_line_without_its_colors() {
        assert_eq!(
            after("one\n\x1b[1;32m   Compiling\x1b[0m ñu v1.0\n\n").last_line(),
            "Compiling ñu v1.0"
        );
        assert_eq!(after("10%\r20%\r30%").last_line(), "30%");
        assert_eq!(after("one\n  ").last_line(), "one");
        assert_eq!(after("").last_line(), "");
    }

    #[test]
    fn should_know_where_a_line_starts() {
        assert!(after("").is_line_start());
        assert!(after("one\n\x1b[0m").is_line_start());
        assert!(!after("one").is_line_start());
    }
}
