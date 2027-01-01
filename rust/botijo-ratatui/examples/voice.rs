//! A loudness meter that makes a bot talk. It makes up a voice:
//!
//! ```sh
//! cargo run --release -p botijo-ratatui --example voice
//! ```
//!
//! And it takes real sound as well, in samples of 32 bits at 16 kHz:
//!
//! ```sh
//! arecord -q -t raw -f FLOAT_LE -r 16000 |
//!     cargo run --release -p botijo-ratatui --example voice
//! ```

mod live;

use std::{
    collections::VecDeque,
    f64::consts::TAU,
    io::{self, IsTerminal, Read},
    time::Duration,
};

use botijo::{
    Color, Meter, Options, Rgb, State,
    terminal::{CellColor, Profile},
};
use botijo_ratatui::{Botijo, BotijoState, ask_terminal};
use live::{App, is_interrupt, live, widget};
use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode, MouseEventKind},
    layout::{Alignment, Constraint, Layout, Position},
    style::{Color as Ink, Modifier, Style},
    text::Line,
    widgets::{RenderDirection, Sparkline},
};

/// Samples in a second.
const RATE: f64 = 16_000.0;
const COLOR: Color = Color::Grape;

/// Where the sound comes from.
enum Sound {
    /// Nowhere. It has the seconds that it has lasted so far.
    MadeUp(f64),
    /// Another program.
    Real,
}

impl Sound {
    /// The next samples, from -1 to 1.
    fn listen(&mut self, count: usize) -> Vec<f32> {
        match self {
            Self::MadeUp(time) => (0..count)
                .map(|_| {
                    *time += 1.0 / RATE;
                    voice_at(*time)
                })
                .collect(),
            Self::Real => {
                let mut bytes = vec![0; count * 4];
                // It is silent once it is over.
                let _ = io::stdin().lock().read_exact(&mut bytes);

                bytes.as_chunks().0.iter().map(|bytes| f32::from_le_bytes(*bytes)).collect()
            }
        }
    }
}

/// Something like a voice: syllables with more and less stress, in phrases with
/// pauses between them.
fn voice_at(time: f64) -> f32 {
    let is_silent = (time * 1.1).sin() + 0.5 * (time * 2.7).sin() < -0.6;
    let syllable = (time * 12.0 + (time * 1.9).sin() * 2.0).sin().abs().powi(2);
    let stress = 0.5 + 0.5 * (time * 3.1).sin();
    let tone: f64 = [(140.0, 0.5), (280.0, 0.3), (700.0, 0.15), (2400.0, 0.05)]
        .iter()
        .map(|(pitch, part)| part * (time * TAU * pitch).sin())
        .sum();

    if is_silent { 0.0 } else { (tone * syllable * stress * 0.5) as f32 }
}

struct Studio {
    widget: Botijo,
    bot: BotijoState,
    sound: Sound,
    meter: Meter,
    /// The last levels, from 0 to 100, with the newest one first.
    history: VecDeque<u64>,
    ink: Ink,
    volume: f32,
    is_muted: bool,
}

impl Studio {
    fn new(profile: Profile) -> Self {
        let bot = Options::new("linus").color(COLOR).state(State::Speaking);
        // As close to the colour of the bot as the terminal can show.
        let ink = match profile.colors.closest(COLOR.into()) {
            Some(CellColor::Rgb(Rgb(red, green, blue))) => Ink::Rgb(red, green, blue),
            Some(CellColor::Indexed(index)) => Ink::Indexed(index),
            None => Ink::Reset,
        };

        Self {
            widget: widget(profile),
            bot: BotijoState::new(bot.interactive(true).follow(true)),
            sound: if io::stdin().is_terminal() { Sound::MadeUp(0.0) } else { Sound::Real },
            meter: Meter::new(),
            history: VecDeque::new(),
            ink,
            volume: 1.0,
            is_muted: false,
        }
    }

    /// Goes from speaking to listening and back.
    fn take_turns(&mut self) {
        let options = self.bot.options().clone();
        let is_speaking = options.state.name == State::Speaking.name();

        self.bot.update(options.state(if is_speaking {
            State::Listening
        } else {
            State::Speaking
        }));
    }
}

impl App for Studio {
    fn draw(&mut self, frame: &mut Frame) {
        let [face, status, _, graph, _, keys] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let dim = Style::new().add_modifier(Modifier::DIM);
        let text =
            format!("{} · volume {:.0} %", self.bot.options().state.name, self.volume * 100.0);
        let levels = Sparkline::default()
            .data(self.history.iter().copied())
            .max(100)
            .direction(RenderDirection::RightToLeft)
            .style(Style::new().fg(self.ink));

        frame.render_stateful_widget(&self.widget, face, &mut self.bot);
        frame.render_widget(Line::raw(text).alignment(Alignment::Center), status);
        frame.render_widget(levels, graph);
        frame.render_widget(
            Line::styled(" space mute   ↑↓ volume   l listen or speak   q quit", dim),
            keys,
        );
    }

    fn handle(&mut self, event: &Event) -> bool {
        match event {
            Event::Key(key) if is_interrupt(*key) => return false,
            Event::Key(key) if key.is_press() => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return false,
                KeyCode::Char(' ') => self.is_muted = !self.is_muted,
                KeyCode::Char('l') => self.take_turns(),
                KeyCode::Up => self.volume = (self.volume + 0.1).min(2.0),
                KeyCode::Down => self.volume = (self.volume - 0.1).max(0.0),
                _ => {}
            },
            Event::Mouse(mouse) => {
                self.bot.set_pointer(Position::new(mouse.column, mouse.row));

                match mouse.kind {
                    MouseEventKind::Down(_) => self.bot.press(),
                    MouseEventKind::Up(_) => self.bot.release(),
                    _ => {}
                }
            }
            _ => {}
        }

        true
    }

    fn advance(&mut self, elapsed: Duration) -> bool {
        let seconds = elapsed.as_secs_f64();
        let volume = if self.is_muted { 0.0 } else { self.volume };
        let mut samples = self.sound.listen((seconds * RATE) as usize);

        for sample in &mut samples {
            *sample *= volume;
        }

        // This is all there is to do for a bot to follow a sound.
        let level = self.meter.hear(&samples, seconds);

        self.bot.set_level(level);
        self.bot.advance(elapsed);
        self.history.push_front((level * 100.0) as u64);
        self.history.truncate(500);
        true
    }
}

fn main() -> io::Result<()> {
    live(&mut Studio::new(ask_terminal(Duration::from_millis(500))))
}
