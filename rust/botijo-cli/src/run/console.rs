use std::{
    fs::File,
    io::{self, IsTerminal, Write},
    os::fd::{AsFd, BorrowedFd},
};

use rustix::{
    event::{PollFd, PollFlags, poll},
    process::getpgrp,
    termios::{Winsize, tcgetpgrp, tcgetwinsize},
};

/// The size of a terminal that does not say it.
pub(super) const UNKNOWN: Winsize = Winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };

/// The terminal that somebody is looking at.
#[derive(Debug)]
pub(super) struct Console(File);

impl Console {
    /// The one of the standard error, since the output of a command often goes to
    /// a file or to another program. There may be none.
    pub(super) fn find() -> Option<Self> {
        let [error, output] = [io::stderr().is_terminal(), io::stdout().is_terminal()];
        let fd = match (error, output) {
            (true, _) => io::stderr().as_fd().try_clone_to_owned(),
            (_, true) => io::stdout().as_fd().try_clone_to_owned(),
            _ => return None,
        };

        fd.ok().map(|fd| Self(fd.into()))
    }

    pub(super) fn size(&self) -> Winsize {
        tcgetwinsize(&self.0).unwrap_or(UNKNOWN)
    }

    /// Whether we are what somebody is using, and not something behind it.
    pub(super) fn is_in_front(&self) -> bool {
        tcgetpgrp(&self.0).is_ok_and(|group| group == getpgrp())
    }
}

impl AsFd for Console {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl Write for &Console {
    /// Waits for a terminal that is busy. Some commands change that for everybody
    /// that shares it.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        loop {
            match (&self.0).write(bytes) {
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    poll(&mut [PollFd::new(&self.0, PollFlags::OUT)], None)?;
                }
                result => return result,
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
