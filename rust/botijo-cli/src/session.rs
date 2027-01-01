use std::{
    io::{self, BufWriter, Stdout, Write, stdout},
    panic,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use ratatui::{
    Frame, Terminal, TerminalOptions, Viewport,
    backend::CrosstermBackend,
    crossterm::{
        cursor::{MoveTo, Show},
        event::{self, DisableMouseCapture, EnableMouseCapture, Event},
        execute, queue,
        terminal::{
            BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate, EnterAlternateScreen,
            LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
        },
    },
};

/// A whole frame fits, so that it goes out in one piece.
const FRAME_BYTES: usize = 64 * 1024;
/// A row below all the others. Terminals stay in the last one.
const BOTTOM: u16 = 9999;

/// The terminal while a bot lives in it. It goes back to how it was when this is
/// dropped, and also on a panic.
pub(crate) struct Session {
    terminal: Terminal<CrosstermBackend<BufWriter<Stdout>>>,
    /// The signal that has asked us to leave, if any.
    signal: Arc<AtomicUsize>,
}

/// Whether the other screen of the terminal is in use.
static IS_FULL: AtomicBool = AtomicBool::new(false);

/// Leaves the terminal as it was. There is nothing to do if it is gone.
fn restore() {
    let mut output = stdout();
    let _ = execute!(output, EndSynchronizedUpdate, DisableMouseCapture, Show);

    if IS_FULL.swap(false, Ordering::Relaxed) {
        // GNU screen has no other one unless somebody asks for it. There, what
        // comes next goes below what it shows.
        let _ = execute!(
            output,
            MoveTo(0, BOTTOM),
            Clear(ClearType::CurrentLine),
            LeaveAlternateScreen
        );
    }

    let _ = disable_raw_mode();
}

fn restore_on_panic() {
    let before = panic::take_hook();

    panic::set_hook(Box::new(move |info| {
        restore();
        before(info);
    }));
}

/// Notes down any signal that asks a program to leave, instead of leaving at
/// once.
#[cfg(unix)]
fn watch_signals(signal: &Arc<AtomicUsize>) -> io::Result<()> {
    use signal_hook::consts::{SIGINT, SIGQUIT, SIGTERM};

    for number in [SIGINT, SIGTERM, SIGQUIT] {
        signal_hook::flag::register_usize(number, Arc::clone(signal), number as usize)?;
    }

    leave_with_the_terminal()
}

#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "it can fail on Unix")]
fn watch_signals(_: &Arc<AtomicUsize>) -> io::Result<()> {
    Ok(())
}

/// Ends the program when its terminal closes or a connection is lost. It has a
/// thread of its own because waiting for a key in a terminal that is gone never
/// ends.
#[cfg(unix)]
fn leave_with_the_terminal() -> io::Result<()> {
    use std::{process, thread};

    use signal_hook::{consts::SIGHUP, iterator::Signals};

    let mut signals = Signals::new([SIGHUP])?;

    thread::spawn(move || {
        if signals.forever().next().is_some() {
            restore();
            process::exit(128 + SIGHUP);
        }
    });

    Ok(())
}

impl Session {
    /// Takes some rows where the cursor is, and leaves the rest alone.
    pub(crate) fn inline(rows: u16) -> io::Result<Self> {
        Self::new(Viewport::Inline(rows))
    }

    /// Takes the whole terminal.
    pub(crate) fn full() -> io::Result<Self> {
        IS_FULL.store(true, Ordering::Relaxed);
        execute!(stdout(), EnterAlternateScreen, Clear(ClearType::All))?;

        Self::new(Viewport::Fullscreen)
    }

    fn new(viewport: Viewport) -> io::Result<Self> {
        let signal = Arc::new(AtomicUsize::new(0));

        restore_on_panic();
        watch_signals(&signal)?;
        enable_raw_mode()?;

        let output = BufWriter::with_capacity(FRAME_BYTES, stdout());
        let terminal =
            Terminal::with_options(CrosstermBackend::new(output), TerminalOptions { viewport })
                .inspect_err(|_| restore())?;

        execute!(stdout(), EnableMouseCapture).inspect_err(|_| restore())?;

        Ok(Self { terminal, signal })
    }

    /// Draws a frame, which the terminal shows all at once.
    pub(crate) fn draw(&mut self, draw: impl FnOnce(&mut Frame)) -> io::Result<()> {
        queue!(self.terminal.backend_mut(), BeginSynchronizedUpdate)?;
        self.terminal.draw(draw)?;
        execute!(self.terminal.backend_mut(), EndSynchronizedUpdate)
    }

    /// The exit code for the signal that has asked us to leave, if there is one.
    pub(crate) fn exit_code(&self) -> Option<u8> {
        let signal = self.signal.load(Ordering::Relaxed);

        (signal > 0).then(|| (128 + signal) as u8)
    }

    /// Goes on writing from a row of the screen.
    pub(crate) fn finish_at(&mut self, row: u16) -> io::Result<()> {
        execute!(self.terminal.backend_mut(), MoveTo(0, row))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.terminal.backend_mut().flush();

        restore();
    }
}

/// Measures the time between frames.
pub(crate) struct Clock {
    last: Instant,
    frame: Duration,
}

impl Clock {
    pub(crate) fn new(frames_a_second: u32) -> Self {
        Self { last: Instant::now(), frame: Duration::from_secs(1) / frames_a_second }
    }

    /// When the next frame has to be drawn.
    pub(crate) fn next(&self) -> Instant {
        self.last + self.frame
    }

    /// Starts another frame. Returns how long the last one took.
    pub(crate) fn tick(&mut self) -> Duration {
        let elapsed = self.last.elapsed();

        self.last = Instant::now();
        elapsed
    }
}

/// What happens in the terminal until the time of the next frame.
pub(crate) fn events(until: Instant) -> io::Result<Vec<Event>> {
    let mut events = Vec::new();

    loop {
        let left = until.saturating_duration_since(Instant::now());

        if event::poll(left)? {
            // Releasing a key is no news, and some terminals do tell.
            events.push(event::read()?);
            events.retain(|event| !event.is_key_release());
        }

        if left.is_zero() {
            return Ok(events);
        }
    }
}
