use std::os::fd::AsFd;

use rustix::termios::{
    InputModes, LocalModes, OptionalActions, SpecialCodeIndex, Termios, tcgetattr, tcsetattr,
};

use super::console::Console;

/// How a terminal reads the keyboard: whether it waits for whole lines, shows
/// what somebody types, and so on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Manners {
    local: LocalModes,
    input: InputModes,
    /// The fewest bytes to wait for, and how long.
    patience: [u8; 2],
}

const PATIENCE: [SpecialCodeIndex; 2] = [SpecialCodeIndex::VMIN, SpecialCodeIndex::VTIME];

impl Manners {
    fn of(termios: &Termios) -> Self {
        Self {
            local: termios.local_modes,
            input: termios.input_modes,
            patience: PATIENCE.map(|index| termios.special_codes[index]),
        }
    }

    /// Makes the same changes to a terminal as from some other manners to these.
    fn apply(&self, from: &Self, termios: &mut Termios) {
        let (local, input) = (self.local ^ from.local, self.input ^ from.input);

        termios.local_modes = (termios.local_modes - local) | (self.local & local);
        termios.input_modes = (termios.input_modes - input) | (self.input & input);

        if self.patience != from.patience {
            for (index, value) in PATIENCE.into_iter().zip(self.patience) {
                termios.special_codes[index] = value;
            }
        }
    }
}

/// The keyboard of the terminal that somebody is looking at. Programs that take
/// the whole screen change how it works through the terminal they print to, which
/// is ours, so somebody has to pass it on.
#[derive(Debug)]
pub(super) struct Keyboard<'a> {
    console: &'a Console,
    /// How it was at first.
    before: Termios,
    /// How the terminal of the command was at first, and how it is now.
    first: Manners,
    now: Manners,
}

impl<'a> Keyboard<'a> {
    /// There is none if the command does not print to a terminal.
    pub(super) fn of(console: &'a Console, inner: impl AsFd) -> Option<Self> {
        let first = Manners::of(&tcgetattr(inner).ok()?);

        Some(Self { console, before: tcgetattr(console).ok()?, first, now: first })
    }

    /// Does what the command has asked of its own terminal.
    pub(super) fn follow(&mut self, inner: impl AsFd) {
        let Ok(wanted) = tcgetattr(inner).map(|termios| Manners::of(&termios)) else { return };

        if wanted == self.now {
            return;
        }

        if wanted == self.first {
            self.restore();
        } else if let Ok(mut termios) = tcgetattr(self.console) {
            wanted.apply(&self.now, &mut termios);
            // If the terminal is gone, so is its keyboard.
            let _ = tcsetattr(self.console, OptionalActions::Now, &termios);
        }

        self.now = wanted;
    }

    /// Leaves it as it was, until the next time that it has to follow.
    pub(super) fn restore(&mut self) {
        if self.now != self.first {
            let _ = tcsetattr(self.console, OptionalActions::Now, &self.before);
        }

        self.now = self.first;
    }
}

impl Drop for Keyboard<'_> {
    fn drop(&mut self) {
        self.restore();
    }
}
