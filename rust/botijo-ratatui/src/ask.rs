use std::time::Duration;

use botijo::terminal::Profile;

/// Finds out what the terminal can show: its background, its colours and the
/// finest blocks that it draws well. What it does not say comes from the
/// environment, as in [`Profile::from_env`].
///
/// Call it before anything reads the keyboard, since the answers come from
/// there. It takes as long as they do: one trip over SSH, or `limit` if the
/// terminal never answers. Half a second is plenty for that.
///
/// It is fine to call it in raw mode or out of it, and when there is no terminal
/// at all. On Windows it asks nothing and goes by the environment. The same if
/// somebody has already typed something, which is for whoever reads next. What is
/// typed while it waits for the answers gets lost among them.
pub fn ask_terminal(limit: Duration) -> Profile {
    let mut profile = Profile::from_env();

    if profile.is_talkative() {
        platform::ask(&mut profile, limit);
    }

    profile
}

#[cfg(unix)]
mod platform {
    use std::{
        fs::File,
        io::{self, Read, Write},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    use botijo::terminal::Profile;
    use rustix::{
        io::ioctl_fionread,
        process::getpgrp,
        termios::{OptionalActions, SpecialCodeIndex, Termios, tcgetattr, tcgetpgrp, tcsetattr},
    };

    /// The terminal without echo and without waiting for whole lines, until this
    /// is dropped.
    struct Quiet {
        terminal: File,
        before: Termios,
    }

    /// Whether somebody has typed something that nobody has read.
    fn has_keys(terminal: &File) -> bool {
        ioctl_fionread(terminal).is_ok_and(|count| count > 0)
    }

    impl Quiet {
        fn new() -> io::Result<Self> {
            let terminal = File::options().read(true).write(true).open("/dev/tty")?;

            // Whoever is in the background must not touch the terminal.
            if tcgetpgrp(&terminal)? != getpgrp() || has_keys(&terminal) {
                return Err(io::ErrorKind::ResourceBusy.into());
            }

            let before = tcgetattr(&terminal)?;
            let mut raw = before.clone();

            raw.make_raw();
            // Reading returns after a tenth of a second without anything.
            raw.special_codes[SpecialCodeIndex::VMIN] = 0;
            raw.special_codes[SpecialCodeIndex::VTIME] = 1;
            tcsetattr(&terminal, OptionalActions::Now, &raw)?;

            let quiet = Self { terminal, before };

            // A line by half was out of sight until now.
            if has_keys(&quiet.terminal) {
                return Err(io::ErrorKind::ResourceBusy.into());
            }

            Ok(quiet)
        }
    }

    impl Drop for Quiet {
        fn drop(&mut self) {
            let _ = tcsetattr(&self.terminal, OptionalActions::Now, &self.before);
        }
    }

    pub(super) fn ask(profile: &mut Profile, limit: Duration) {
        // Without answers, what is known has to do.
        let _ = talk(profile, limit);
    }

    fn talk(profile: &mut Profile, limit: Duration) -> io::Result<()> {
        let mut quiet = Quiet::new()?;
        let start = Instant::now();
        let mut replies = Vec::new();

        quiet.terminal.write_all(profile.questions().as_bytes())?;

        while start.elapsed() < limit {
            let mut chunk = [0; 256];
            let count = quiet.terminal.read(&mut chunk)?;

            replies.extend_from_slice(&chunk[..count]);

            if count > 0 && profile.hear(&replies) {
                break;
            }
        }

        if profile.tmux {
            let _ = look_behind_tmux(profile);
        }

        Ok(())
    }

    /// Tmux answers for itself, but it knows the terminal that it runs in, and
    /// whether pictures can go through.
    fn look_behind_tmux(profile: &mut Profile) -> Option<()> {
        let reply = Command::new("tmux")
            .args(["display-message", "-p", "#{allow-passthrough} #{client_termtype}"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let reply = String::from_utf8(reply.stdout).ok()?;
        let (passthrough, name) = reply.trim().split_once(' ')?;

        profile.meet(name);
        profile.pictures &= !["off", "0"].contains(&passthrough);
        Some(())
    }
}

#[cfg(not(unix))]
mod platform {
    use std::time::Duration;

    use botijo::terminal::Profile;

    pub(super) fn ask(_: &mut Profile, _: Duration) {}
}
