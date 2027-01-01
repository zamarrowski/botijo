use std::{
    fs::File,
    io::{self, Read, Write},
    process::{Child, ExitStatus},
    time::{Duration, Instant},
};

use botijo::{
    State,
    terminal::{Colors, Profile},
};
use botijo_ratatui::{Botijo, BotijoState};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Line,
    widgets::{StatefulWidget, Widget},
};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    io::Errno,
    process::{Pid, Signal, kill_current_process_group, kill_process},
    termios::{Winsize, tcsetwinsize},
};
use signal_hook::{
    consts::{SIGCHLD, SIGCONT, SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGTSTP, SIGWINCH},
    low_level::{emulate_default_handler, siginfo::Origin},
};

use super::{
    command::{code_of, ending_of, open_terminal, start},
    console::Console,
    dock::Dock,
    kept::Kept,
    keyboard::Keyboard,
    report::{BOT, Ending, GAP, over, picture, summary, title_of, working},
    signals::Signals,
    watch::Watch,
};
use crate::{args::Run, session::Clock};

/// Room over the bot, which also keeps it away from the output.
const AIR: u16 = 1;
const ROWS: u16 = BOT[1] + AIR;
/// The smallest terminal with a place for the bot.
const SMALLEST: [u16; 2] = [30, 12];
/// A command that leaves something by half for this long is not going to end it.
const PATIENCE: Duration = Duration::from_millis(100);
/// How long the bot has to show that it is glad or sad, at most.
const MOMENT: Duration = Duration::from_millis(900);
/// Scripts are in a hurry, so it is never a large part of what the command takes.
const SHARE: u32 = 10;
/// How much is read at once. No terminal holds as much.
const CHUNK: usize = 64 * 1024;

/// A command that works, and the bot that works with it.
struct Live<'a> {
    console: &'a Console,
    size: Winsize,
    dock: Option<Dock<&'a Console>>,
    widget: Botijo,
    bot: BotijoState,
    title: String,
    child: Child,
    /// What the command prints, until it closes it.
    output: Option<File>,
    chunk: Vec<u8>,
    watch: Watch,
    /// When it printed something for the last time.
    heard: Instant,
    /// What it has printed, if nobody has to see it yet.
    kept: Option<Kept>,
    signals: Signals,
    started: Instant,
    clock: Clock,
    keyboard: Option<Keyboard<'a>>,
}

/// Whether there is a place for the bot.
fn has_room(console: &Console, size: Winsize) -> bool {
    size.ws_col >= SMALLEST[0] && size.ws_row >= SMALLEST[1] && console.is_in_front()
}

/// What the command has for itself, over the bot.
fn rest_of(size: Winsize) -> Winsize {
    let rows = size.ws_row - ROWS;
    let height = u32::from(size.ws_ypixel) * u32::from(rows) / u32::from(size.ws_row);

    Winsize { ws_row: rows, ws_ypixel: height as u16, ..size }
}

/// Runs a command with a bot next to it.
pub(super) fn live(run: &Run, console: &Console) -> io::Result<u8> {
    let profile = run.screen.profile(true);
    let mut live = Live::new(run, console, &profile)?;
    let status = live.work()?;
    let ending = ending_of(status);

    // The terminal may be gone by now. What matters is how the command has ended.
    let _ = live.finish(ending, &profile, run.has_bell);

    // A script has to know that somebody wants it to stop, not only this.
    if ending == Ending::Interrupted {
        emulate_default_handler(SIGINT)?;
    }

    Ok(code_of(status))
}

impl<'a> Live<'a> {
    fn new(run: &Run, console: &'a Console, profile: &Profile) -> io::Result<Self> {
        let signals = Signals::listen(&[
            SIGCHLD, SIGINT, SIGQUIT, SIGTERM, SIGHUP, SIGTSTP, SIGCONT, SIGWINCH,
        ])?;
        let size = console.size();
        let inner = if has_room(console, size) { rest_of(size) } else { size };
        let (output, writer) = open_terminal(inner)?;
        let keyboard = Keyboard::of(console, &output);
        let child = start(run, &writer)?;
        let now = Instant::now();
        let mut live = Self {
            console,
            size,
            dock: None,
            widget: Botijo::new().profile(profile.clone()),
            bot: BotijoState::new(run.bot.clone()),
            title: title_of(&run.command),
            child,
            output: Some(output),
            chunk: vec![0; CHUNK],
            watch: Watch::default(),
            heard: now,
            kept: run.is_quiet.then(Kept::default),
            signals,
            started: now,
            clock: run.screen.clock(),
            keyboard,
        };

        live.settle()?;
        live.advance(Duration::ZERO);
        Ok(live)
    }

    /// Goes to the bottom of the terminal, if there is a place for the bot, and
    /// tells the command how much is left for it.
    fn settle(&mut self) -> io::Result<()> {
        let size = self.console.size();
        let has_room = has_room(self.console, size);
        let place = [size.ws_col, size.ws_row];

        match &mut self.dock {
            Some(dock) if has_room => dock.resize(place)?,
            None if has_room => self.dock = Some(Dock::open(self.console, place, ROWS)?),
            _ => self.dock = None,
        }

        if let Some(output) = &self.output {
            tcsetwinsize(output, if has_room { rest_of(size) } else { size })?;
        }

        // The command may have looked at its size before we could change it.
        if size != self.size {
            self.size = size;
            kill_current_process_group(Signal::WINCH)?;
        }

        Ok(())
    }

    /// Waits for the command to end. Meanwhile, the bot works and what the
    /// command prints is shown.
    fn work(&mut self) -> io::Result<ExitStatus> {
        loop {
            if self.wait(self.clock.next())? {
                self.relay();
            }

            let signals = self.signals.take();

            for origin in &signals {
                self.tell(origin);
                self.react(origin.signal)?;
            }

            let is_time = self.clock.next() <= Instant::now();

            if is_time || self.dock.as_ref().is_some_and(Dock::is_hurt) {
                let elapsed = self.clock.tick();

                self.advance(elapsed);
            }

            let may_be_over = is_time || signals.iter().any(|origin| origin.signal == SIGCHLD);
            let status = may_be_over.then(|| self.child.try_wait()).transpose()?.flatten();

            if let Some(status) = status {
                self.drain()?;
                return Ok(status);
            }
        }
    }

    /// Waits until some time for the command to print something or for a signal.
    /// Returns whether there is something to read.
    fn wait(&self, until: Instant) -> io::Result<bool> {
        let left = until.saturating_duration_since(Instant::now());
        let left = Timespec::try_from(left).map_err(io::Error::other)?;
        let mut sources = vec![PollFd::new(&self.signals, PollFlags::IN)];

        sources.extend(self.output.iter().map(|output| PollFd::new(output, PollFlags::IN)));

        match poll(&mut sources, Some(&left)) {
            Ok(_) => Ok(sources.get(1).is_some_and(|output| !output.revents().is_empty())),
            Err(Errno::INTR) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    /// Passes on some of what the command has printed. Returns how much.
    fn relay(&mut self) -> usize {
        let Some(output) = &mut self.output else { return 0 };
        let count = match output.read(&mut self.chunk) {
            Ok(count @ 1..) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return 0,
            // Nobody can print there any more.
            _ => {
                self.output = None;
                return 0;
            }
        };
        let bytes = &self.chunk[..count];

        self.heard = Instant::now();
        self.watch.read(bytes);

        if let Some(kept) = &mut self.kept {
            kept.add(bytes);
            return count;
        }

        // If the terminal is gone, the command may go on without it.
        let _ = self.console.write_all(bytes);

        if let Some(dock) = &mut self.dock {
            dock.hurt(self.watch.take_damage());
        }

        count
    }

    /// Passes on what is left once the command has ended. Something that it has
    /// left working may print there for ever, and nobody waits for that.
    fn drain(&mut self) -> io::Result<()> {
        let mut patience = PATIENCE;
        let mut count = 0;

        while self.output.is_some() && !patience.is_zero() && count < CHUNK {
            let start = Instant::now();
            let has_more = self.wait(start + patience)?;

            // A terminal that takes its time to show it does not count.
            patience = patience.saturating_sub(start.elapsed());
            self.signals.take();

            if has_more {
                count += self.relay();
            }
        }

        Ok(())
    }

    /// Passes on what the command prints before it stops for a while, such as
    /// leaving the screen as it was.
    fn listen_to_the_last(&mut self) -> io::Result<()> {
        let end = Instant::now() + PATIENCE;

        while self.output.is_some() && Instant::now() < end && self.wait(end)? {
            self.relay();
        }

        Ok(())
    }

    /// Tells the command about a signal that it does not know of. What the keyboard
    /// sends goes to everybody, and many take a second Ctrl+C for something else.
    fn tell(&self, origin: &Origin) {
        let child = Pid::from_child(&self.child);
        let is_news = match (origin.signal, &origin.process) {
            (SIGCHLD | SIGWINCH, _) => false,
            (_, Some(sender)) => sender.pid != child.as_raw_pid(),
            // Maybe only we know that the terminal is gone.
            (signal, None) => [SIGHUP, SIGTERM].contains(&signal),
        };

        if let Some(signal) = Signal::from_named_raw(origin.signal).filter(|_| is_news) {
            // It may have just ended.
            let _ = kill_process(child, signal);
        }
    }

    fn react(&mut self, signal: i32) -> io::Result<()> {
        match signal {
            SIGTSTP => {
                self.listen_to_the_last()?;
                self.dock = None;

                if let Some(keyboard) = &mut self.keyboard {
                    keyboard.restore();
                }

                emulate_default_handler(SIGTSTP)?;
            }
            SIGCONT | SIGWINCH => self.settle()?,
            _ => {}
        }

        Ok(())
    }

    /// Whether the bot can be drawn now without breaking what the command prints.
    fn is_free(&self) -> bool {
        let is_over = self.heard.elapsed() > PATIENCE && self.watch.is_free_at_last();

        self.kept.is_some() || self.watch.is_free() || is_over
    }

    /// Lets some time pass for the bot, and draws it.
    fn advance(&mut self, elapsed: Duration) {
        let said = self.kept.as_ref().map(|_| self.watch.last_line());
        let lines =
            |columns| working(&self.title, self.started.elapsed(), said.as_deref(), columns);
        let words = lines(self.size.ws_col.saturating_sub(GAP * 3 + BOT[0]));

        self.bot.advance(elapsed);

        if let (Some(keyboard), Some(output)) = (&mut self.keyboard, &self.output) {
            keyboard.follow(output);
        }

        if self.is_free() {
            self.draw(words);
        }
    }

    fn draw(&mut self, words: [Line; 2]) {
        let Some(dock) = &mut self.dock else { return };
        let area = dock.area();
        let mut frame = Buffer::empty(area);
        let left = GAP + BOT[0] + GAP;

        (&self.widget).render(Rect::new(GAP, 0, BOT[0], ROWS), &mut frame, &mut self.bot);

        for (row, line) in words.into_iter().enumerate() {
            let place = Rect::new(left, AIR + 1 + row as u16, area.width - left, 1);

            line.render(place, &mut frame);
        }

        if dock.draw(frame).is_err() {
            self.dock = None;
        }
    }

    /// Lets the bot be glad or sad for a moment, and leaves the result written.
    fn finish(mut self, ending: Ending, profile: &Profile, has_bell: bool) -> io::Result<()> {
        let elapsed = self.started.elapsed();
        let state = match ending {
            Ending::Success => State::Success,
            Ending::Interrupted => State::Sad,
            _ => State::Error,
        };
        let bot = self.bot.options().clone().state(state);
        let columns = self.size.ws_col.saturating_sub(GAP * 3 + BOT[0]);
        let has_colors = profile.colors != Colors::None;
        let words = over(&self.title, elapsed, ending, columns, has_colors);

        self.bot.update(bot.clone());
        self.celebrate(&words, MOMENT.min(elapsed / SHARE))?;

        let has_dock = self.dock.take().is_some();

        if let Some(kept) = self.kept.as_ref().filter(|_| ending != Ending::Success) {
            kept.print(self.console)?;
        }

        let is_shown = self.kept.is_none() || ending != Ending::Success;
        // The terminal may have written something in that line, such as `^C`.
        let start = if is_shown && !self.watch.is_line_start() { "\r\n" } else { "\r\x1b[K" };
        let bell = if has_bell { "\x07" } else { "" };
        let text = if has_dock { picture(&bot, profile, &words) } else { summary(&words) };

        self.console.write_all([start, &text, bell].concat().as_bytes())
    }

    fn celebrate(&mut self, words: &[Line<'static>; 2], time: Duration) -> io::Result<()> {
        let end = Instant::now() + time;

        while self.dock.is_some() && Instant::now() < end {
            if self.wait(self.clock.next())? {
                self.relay();
            }

            self.bot.advance(self.clock.tick());
            self.draw(words.clone());

            // Somebody is in even more of a hurry.
            if self.signals.take().iter().any(|origin| origin.signal != SIGCHLD) {
                break;
            }
        }

        Ok(())
    }
}
