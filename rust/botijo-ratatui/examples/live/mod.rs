//! The loop that the examples share. Copy it if it fits your app.

use std::{
    io::{self, Write, stdout},
    panic,
    time::{Duration, Instant},
};

use botijo::terminal::Profile;
use botijo_ratatui::Botijo;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::{
        event::{
            self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyModifiers,
        },
        execute, queue,
        terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
    },
};

/// Thirty frames a second are smooth in a terminal, and little to send over SSH.
const FRAME: Duration = Duration::from_millis(33);

/// Something that lives in the terminal.
pub(crate) trait App {
    /// Draws it.
    fn draw(&mut self, frame: &mut Frame);

    /// Reacts to a key or to the mouse. Returns whether to go on.
    fn handle(&mut self, event: &Event) -> bool;

    /// Lets some time pass. Returns whether there is anything new to draw.
    fn advance(&mut self, elapsed: Duration) -> bool;
}

/// Draws bots for a terminal like that: with real pixels if it can show them and
/// this is built with `--features pixels`, and with characters if not.
pub(crate) fn widget(profile: Profile) -> Botijo {
    let widget = Botijo::new().profile(profile);

    #[cfg(feature = "pixels")]
    let widget = widget.pixels(true);

    widget
}

/// Whether a key is how one stops a program.
pub(crate) fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

/// Whatever happens until some time.
fn events(until: Instant) -> io::Result<Vec<Event>> {
    let mut events = Vec::new();

    while event::poll(until.saturating_duration_since(Instant::now()))? {
        events.push(event::read()?);
    }

    Ok(events)
}

/// Shows an app until it has had enough, and leaves the terminal as it was.
pub(crate) fn live(app: &mut impl App) -> io::Result<()> {
    ratatui::run(|terminal| {
        let before = panic::take_hook();

        panic::set_hook(Box::new(move |info| {
            let _ = execute!(stdout(), DisableMouseCapture);
            before(info);
        }));
        execute!(stdout(), EnableMouseCapture)?;

        let result = turn_by_turn(app, terminal);

        execute!(stdout(), DisableMouseCapture)?;
        result
    })
}

fn turn_by_turn(app: &mut impl App, terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut last = Instant::now();
    let mut has_news = true;

    loop {
        if has_news {
            // The terminal waits for the whole frame, so nothing is seen by half.
            queue!(stdout(), BeginSynchronizedUpdate)?;
            terminal.draw(|frame| app.draw(frame))?;
            execute!(stdout(), EndSynchronizedUpdate)?;
            stdout().flush()?;
        }

        let events = events(last + FRAME)?;

        if !events.iter().all(|event| app.handle(event)) {
            return Ok(());
        }

        has_news = app.advance(last.elapsed()) || !events.is_empty();
        last = Instant::now();
    }
}
