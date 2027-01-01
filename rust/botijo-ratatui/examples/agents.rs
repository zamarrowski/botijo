//! A dashboard of agents that work by themselves, each one with its own face.
//!
//! ```sh
//! cargo run --release -p botijo-ratatui --example agents
//! ```

mod live;

use std::{
    hash::{BuildHasher, RandomState},
    io,
    time::Duration,
};

use botijo::{
    Gesture, Options, State,
    terminal::{Colors, Profile},
};
use botijo_ratatui::{Botijo, BotijoState, ask_terminal};
use live::{App, is_interrupt, live, widget};
use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode, MouseButton, MouseEvent, MouseEventKind},
    layout::{Alignment, Constraint, Layout, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
};

/// A face of 8 × 4 cells fits in a row of the list and still says how it goes.
const FACE: u16 = 8;
const ROW: u16 = 4;
/// Columns of the one that is chosen. It is left out where there are fewer than
/// [`WIDE`].
const DETAILS: u16 = 32;
const WIDE: u16 = 78;
const DIM: Style = Style::new().add_modifier(Modifier::DIM);
const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);

const NAMES: [&str; 5] = ["ada", "linus", "grace", "margaret", "dennis"];
/// Twice as many as agents, so that nobody takes up what another one is doing.
const TASKS: [&str; NAMES.len() * 2] = [
    "Fix the login form",
    "Make the search faster",
    "Write the release notes",
    "Move the database",
    "Translate the docs",
    "Clean up old branches",
    "Test the checkout",
    "Draw the new icons",
    "Speed up the build",
    "Answer the new issues",
];

/// What an agent does for some seconds, and what it says about it.
type Step = (State, f32, &'static str);

const WORK: [Step; 5] = [
    (State::Thinking, 3.0, "thinking about it"),
    (State::Searching, 3.5, "looking for the right file"),
    (State::Reading, 3.0, "reading src/main.rs"),
    (State::Writing, 5.0, "writing, +42 −17"),
    (State::Working, 4.5, "running the tests"),
];
const QUESTION: Step = (State::Waiting, 15.0, "may I push it?");
const MISTAKE: Step = (State::Error, 3.0, "two tests fail, trying again");
const SUCCESS: Step = (State::Success, 4.0, "done, all tests pass");

/// A random number from 0 to 1.
fn random() -> f32 {
    (RandomState::new().hash_one(0) % 1000) as f32 / 1000.0
}

struct Agent {
    name: &'static str,
    bot: BotijoState,
    task: usize,
    /// The place in [`WORK`] of its next step.
    next: usize,
    says: &'static str,
    /// Seconds until then.
    left: f32,
    log: Vec<&'static str>,
}

impl Agent {
    fn new(name: &'static str, task: usize) -> Self {
        let bot = BotijoState::new(Options::new(name).interactive(true).follow(true));
        let next = (random() * WORK.len() as f32) as usize;
        let mut agent = Self { name, bot, task, next, says: "", left: 0.0, log: Vec::new() };

        agent.go_on();
        agent
    }

    fn start(&mut self, (state, seconds, says): Step) {
        self.says = says;
        self.left = seconds * (0.6 + random());
        self.log.push(says);

        // The bot finds its own way from one state to the next.
        let options = self.bot.options().clone().state(state);

        self.bot.update(options);
    }

    fn is_waiting(&self) -> bool {
        self.says == QUESTION.2
    }

    fn is_over(&self) -> bool {
        self.says == SUCCESS.2
    }

    /// Goes on to what comes after this.
    fn go_on(&mut self) {
        if self.is_over() {
            self.task = (self.task + NAMES.len()) % TASKS.len();
            self.log.clear();
            self.next = 0;
        }

        match WORK.get(self.next) {
            Some(step) => {
                self.start(*step);
                self.next += 1;
            }
            None if self.is_waiting() => self.start(SUCCESS),
            None if random() < 0.3 && self.says != MISTAKE.2 => {
                self.start(MISTAKE);
                self.next = 2;
            }
            None => self.start(QUESTION),
        }
    }

    fn answer(&mut self) {
        if self.is_waiting() {
            self.go_on();
        } else {
            self.bot.play(Gesture::Nod);
        }
    }

    fn advance(&mut self, elapsed: Duration) -> bool {
        self.left -= elapsed.as_secs_f32();

        if self.left <= 0.0 {
            self.go_on();
        }

        self.bot.advance(elapsed)
    }
}

struct Dashboard {
    widget: Botijo,
    agents: Vec<Agent>,
    chosen: usize,
    /// The same as the chosen one, only larger.
    portrait: BotijoState,
    /// Behind the chosen row, if there are colours. Bots melt into whatever is
    /// behind them.
    highlight: Option<Color>,
    rows: Vec<Rect>,
}

impl Dashboard {
    fn new(profile: Profile) -> Self {
        let agents = NAMES.iter().enumerate().map(|(task, name)| Agent::new(name, task)).collect();
        let is_light = profile.background.is_some_and(|ground| ground.0 > 128);
        let has_colors = profile.colors != Colors::None;

        Self {
            widget: widget(profile),
            agents,
            chosen: 0,
            portrait: BotijoState::new("ada"),
            highlight: has_colors.then_some(Color::Indexed(if is_light { 254 } else { 237 })),
            rows: Vec::new(),
        }
    }

    fn draw_row(&mut self, frame: &mut Frame, at: usize, area: Rect) {
        let agent = &mut self.agents[at];
        let [_, face, _, text] = Layout::horizontal([
            Constraint::Length(1),
            Constraint::Length(FACE),
            Constraint::Length(2),
            Constraint::Fill(1),
        ])
        .areas(area);

        let name = match self.highlight.filter(|_| at == self.chosen) {
            Some(color) => {
                frame.render_widget(Block::new().style(Style::new().bg(color)), area);
                BOLD
            }
            None if at == self.chosen => BOLD.add_modifier(Modifier::REVERSED),
            None => BOLD,
        };
        let mark = if agent.is_waiting() { "  ● needs you" } else { "" };
        let lines = vec![
            Line::from(vec![
                Span::styled(agent.name, name),
                Span::styled(mark, Style::new().fg(Color::Yellow)),
            ]),
            Line::raw(TASKS[agent.task]),
            Line::styled(agent.says, DIM),
        ];

        frame.render_stateful_widget(&self.widget, face, &mut agent.bot);
        frame.render_widget(Paragraph::new(lines), text);
    }

    fn draw_details(&mut self, frame: &mut Frame, area: Rect) {
        let agent = &self.agents[self.chosen];
        let [face, name, _, log] = Layout::vertical([
            Constraint::Max(13),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        let title = vec![Line::styled(agent.name, BOLD), Line::raw(TASKS[agent.task])];
        let first = agent.log.len().saturating_sub(log.height.into());
        let lines: Vec<Line> =
            agent.log[first..].iter().map(|says| Line::styled(*says, DIM)).collect();

        frame.render_stateful_widget(&self.widget, face, &mut self.portrait);
        frame.render_widget(Paragraph::new(title).alignment(Alignment::Center), name);
        frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), log);
    }

    fn choose(&mut self, at: usize) {
        self.chosen = at;
    }

    fn point(&mut self, mouse: MouseEvent) {
        let place = Position::new(mouse.column, mouse.row);
        let bots = self.agents.iter_mut().map(|agent| &mut agent.bot).chain([&mut self.portrait]);

        for bot in bots {
            bot.set_pointer(place);

            match mouse.kind {
                MouseEventKind::Down(_) => bot.press(),
                MouseEventKind::Up(_) => bot.release(),
                _ => {}
            }
        }

        if mouse.kind == MouseEventKind::Down(MouseButton::Left)
            && let Some(at) = self.rows.iter().position(|row| row.contains(place))
        {
            self.choose(at);
        }
    }
}

impl App for Dashboard {
    fn draw(&mut self, frame: &mut Frame) {
        let [title, _, body, keys] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let details = if body.width < WIDE { 0 } else { DETAILS };
        let [list, side] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(details)]).areas(body);
        let waiting = self.agents.iter().filter(|agent| agent.is_waiting()).count();
        let summary = format!(" {} agents, {waiting} waiting for you", self.agents.len());

        frame.render_widget(Line::styled(summary, BOLD), title);
        frame.render_widget(
            Line::styled(" ↑↓ choose   enter answer   q quit   or use the mouse", DIM),
            keys,
        );

        self.rows = (0..self.agents.len() as u16)
            .map(|at| Rect { y: list.y + at * ROW, height: ROW, ..list }.intersection(list))
            .collect();

        for (at, row) in self.rows.clone().into_iter().enumerate() {
            self.draw_row(frame, at, row);
        }

        if details > 0 {
            self.draw_details(frame, side);
        }
    }

    fn handle(&mut self, event: &Event) -> bool {
        let count = self.agents.len();

        match event {
            Event::Mouse(mouse) => self.point(*mouse),
            Event::Key(key) if is_interrupt(*key) => return false,
            Event::Key(key) if key.is_press() => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return false,
                KeyCode::Up | KeyCode::Char('k') => self.choose((self.chosen + count - 1) % count),
                KeyCode::Down | KeyCode::Char('j') => self.choose((self.chosen + 1) % count),
                KeyCode::Enter | KeyCode::Char(' ') => self.agents[self.chosen].answer(),
                _ => {}
            },
            _ => {}
        }

        true
    }

    fn advance(&mut self, elapsed: Duration) -> bool {
        let has_news =
            self.agents.iter_mut().fold(false, |news, agent| agent.advance(elapsed) | news);

        // The portrait turns into whoever is chosen.
        self.portrait.update(self.agents[self.chosen].bot.options().clone());
        self.portrait.advance(elapsed) | has_news
    }
}

fn main() -> io::Result<()> {
    live(&mut Dashboard::new(ask_terminal(Duration::from_millis(500))))
}
