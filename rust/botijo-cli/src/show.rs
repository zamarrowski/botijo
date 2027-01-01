use std::{
    io::{self, IsTerminal},
    time::{Duration, Instant},
};

use botijo::{
    Animate, Drawing, Options,
    terminal::{CellPainter, Profile},
};
use botijo_ratatui::{Botijo, BotijoState};
use ratatui::{
    Frame,
    crossterm::{
        event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind},
        terminal,
    },
    layout::{Alignment, Position, Rect},
    style::{Modifier, Style},
    widgets::{Paragraph, StatefulWidget, Widget},
};

use crate::{
    args::Show,
    print,
    session::{Session, events},
};

/// How wide a bot is when nobody says so.
const COLUMNS: u16 = 24;
/// Columns between one bot and the next.
const GAP: u16 = 2;
/// Rows over the bots, for them to jump.
const AIR: u16 = 2;
/// The size of a terminal that does not say it.
const SIZE: (u16, u16) = (80, 24);
const HINT: &str = "press any key to leave";

/// How many columns and rows the terminal has.
fn size() -> (u16, u16) {
    terminal::size().ok().filter(|(width, height)| *width > 0 && *height > 0).unwrap_or(SIZE)
}

/// How many columns and rows each bot gets, so that all of them fit.
fn cell_of(show: &Show, painter: &CellPainter, room: [u16; 2]) -> [u16; 2] {
    let count = show.bots.len() as u16;
    let widest = (room[0].saturating_sub(GAP * (count - 1)) / count).max(1);
    let mut columns = show.columns.unwrap_or(COLUMNS).min(widest);

    while columns > 1 && painter.rows_for(columns) > room[1] {
        columns -= 1;
    }

    [columns, painter.rows_for(columns).max(1)]
}

/// Prints the bots as text, next to each other.
fn print_still(show: &Show, profile: &Profile) -> io::Result<()> {
    let painter = CellPainter::new().profile(profile);
    // A terminal breaks the lines that do not fit, but there is always room below.
    let width = if io::stdout().is_terminal() { size().0 } else { u16::MAX };
    let [columns, rows] = cell_of(show, &painter, [width, u16::MAX]);
    let pictures: Vec<String> = show
        .bots
        .iter()
        .map(|bot| {
            let bot = bot.clone().size(painter.size_in(columns, rows));

            painter.clone().paint(&Drawing::still(&bot), columns, rows).to_string()
        })
        .collect();
    let lines: Vec<String> = (0..usize::from(rows))
        .map(|row| {
            let line: Vec<&str> =
                pictures.iter().filter_map(|picture| picture.lines().nth(row)).collect();

            line.join(&" ".repeat(GAP.into())).trim_end().to_owned() + "\n"
        })
        .collect();

    print(&lines.concat())
}

pub(crate) fn show(show: &Show) -> io::Result<u8> {
    let profile = show.screen.profile(io::stdout().is_terminal());
    let is_seen = io::stdout().is_terminal() && io::stdin().is_terminal();
    // Pixels do not go in a text.
    let is_text = show.is_still && !(show.screen.has_pixels && profile.pictures);

    if is_text || !is_seen {
        print_still(show, &profile)?;
        return Ok(0);
    }

    live(show, &profile)
}

/// Bots that share a part of the screen.
struct Stage {
    widget: Botijo,
    bots: Vec<BotijoState>,
    /// Columns and rows of each one.
    cell: [u16; 2],
    hint: &'static str,
}

impl Stage {
    fn rows(&self) -> u16 {
        AIR + self.cell[1] + u16::from(self.has_names()) + 1
    }

    fn has_names(&self) -> bool {
        self.bots.len() > 1
    }

    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let faint = Style::new().add_modifier(Modifier::DIM);
        let [columns, rows] = self.cell;
        let has_names = self.has_names();
        let mut left = area.x;

        for bot in &mut self.bots {
            let place = Rect::new(left, area.y, columns, rows + AIR).intersection(area);
            // It stands at the bottom, with the room to jump above it.
            (&self.widget).render(place, frame.buffer_mut(), bot);

            if has_names {
                let line = Rect::new(left, place.bottom(), columns, 1).intersection(area);

                Paragraph::new(bot.options().name.as_str())
                    .alignment(Alignment::Center)
                    .render(line, frame.buffer_mut());
            }

            left += columns + GAP;
        }

        let last = Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1);

        Paragraph::new(self.hint).style(faint).render(last, frame.buffer_mut());
    }

    /// Passes an event of the mouse on to the bots.
    fn point(&mut self, mouse: MouseEvent) {
        for bot in &mut self.bots {
            bot.set_pointer(Position::new(mouse.column, mouse.row));

            match mouse.kind {
                MouseEventKind::Down(_) => bot.press(),
                MouseEventKind::Up(_) => bot.release(),
                _ => {}
            }
        }
    }
}

/// Whether a key is how one stops a program.
pub(crate) fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

fn live(show: &Show, profile: &Profile) -> io::Result<u8> {
    let painter = CellPainter::new().profile(profile);
    let (width, height) = size();
    let cell = cell_of(show, &painter, [width, height.saturating_sub(AIR + 2)]);
    let alive = |bot: &Options| BotijoState::new(bot.clone().interactive(true).follow(true));
    let mut stage = Stage {
        widget: show.screen.widget(profile),
        bots: show.bots.iter().map(alive).collect(),
        cell,
        hint: HINT,
    };
    let mut session = Session::inline(stage.rows())?;
    let mut clock = show.screen.clock();
    let seconds = if show.is_still { Some(0.0) } else { show.seconds };
    let end = seconds.map(|seconds| Instant::now() + Duration::from_secs_f64(seconds));

    session.draw(|frame| stage.draw(frame))?;

    if let Some(gesture) = show.gesture {
        stage.bots.iter_mut().for_each(|bot| bot.play(gesture));
    }

    let code = loop {
        let mut has_news = false;

        for event in events(clock.next())? {
            match event {
                Event::Key(key) if is_interrupt(key) => return leave(session, stage, 130),
                Event::Key(_) => return leave(session, stage, 0),
                Event::Mouse(mouse) => stage.point(mouse),
                Event::Resize(..) => has_news = true,
                _ => {}
            }
        }

        if let Some(code) = session.exit_code() {
            break code;
        }

        if end.is_some_and(|end| Instant::now() >= end) {
            break 0;
        }

        let elapsed = clock.tick();

        for bot in &mut stage.bots {
            has_news |= bot.advance(elapsed);
        }

        if has_news {
            session.draw(|frame| stage.draw(frame))?;
        }
    };

    leave(session, stage, code)
}

/// Leaves a still picture of the bots where they were.
fn leave(mut session: Session, mut stage: Stage, code: u8) -> io::Result<u8> {
    let mut last = 0;

    for bot in &mut stage.bots {
        let still = bot.options().clone().animate(Animate::Never);

        *bot = BotijoState::new(still);
    }

    stage.hint = "";
    session.draw(|frame| {
        stage.draw(frame);
        last = frame.area().bottom().saturating_sub(1);
    })?;
    session.finish_at(last)?;

    Ok(code)
}
