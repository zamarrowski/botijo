//! A chat with a bot that listens while you write, thinks, and answers.
//!
//! ```sh
//! cargo run --release -p botijo-ratatui --example chat
//! ```

mod live;

use std::{io, iter, mem, time::Duration};

use botijo::{Gesture, Options, State, terminal::Profile};
use botijo_ratatui::{Botijo, BotijoState, ask_terminal};
use live::{App, is_interrupt, live, widget};
use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode, KeyEvent, MouseEventKind},
    layout::{Constraint, Layout, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

const NAME: &str = "ada";
const DIM: Style = Style::new().add_modifier(Modifier::DIM);
const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);
/// How long it thinks, and how long each word takes.
const THOUGHT: f64 = 1.4;
const WORD: f64 = 0.14;

/// What it knows: words to look for, what to say, and how to look afterwards.
const ANSWERS: [(&[&str], &str, State); 7] = [
    (
        &["hello", "hi", "hey", "hola"],
        "Hello! I am ada. I have no mouth, but I do my best with two eyes.",
        State::Happy,
    ),
    (
        &["who", "what", "name"],
        "I am a few triangles and a lot of springs. My name decides what I look like, so there \
         is nobody else like me. Well, every other ada.",
        State::Idle,
    ),
    (
        &["rust", "ratatui", "terminal"],
        "I am made of half blocks, quadrants or octants, whatever your terminal can draw. Only \
         the cells that change are sent, so I am happy over SSH too.",
        State::Excited,
    ),
    (
        &["love", "cute", "nice", "great", "beautiful"],
        "Oh. Nobody had told me that since I was compiled.",
        State::Love,
    ),
    (&["sad", "bad", "ugly", "hate"], "That was not very nice.", State::Sad),
    (
        &["joke", "funny", "laugh"],
        "Why do programmers mix up Halloween and Christmas? Because 31 in octal is 25 in decimal.",
        State::Laughing,
    ),
    (&["bye", "quit", "exit"], "Bye! Press Esc to leave me here, in the dark.", State::Shy),
];
const DEFAULT: (&str, State) = (
    "I am only an example, so I do not really understand you. Try with hello, a joke, or \
     something nice.",
    State::Idle,
);

/// What the bot is at.
enum Mind {
    Free,
    /// It answers once the seconds are over.
    Thinking(f64),
    /// It says a word each time that they are over.
    Speaking {
        words: Vec<&'static str>,
        left: f64,
        then: State,
    },
}

struct Message {
    is_ours: bool,
    text: String,
}

impl Message {
    /// Who says it, and what, with some air after it.
    fn lines(&self, width: usize) -> Vec<Line<'static>> {
        let (name, style) = if self.is_ours { ("you", DIM) } else { (NAME, BOLD) };
        let names = [name].into_iter().chain(iter::repeat(""));
        let lines = wrap(&self.text, width).into_iter().zip(names).map(|(line, name)| {
            Line::from(vec![Span::styled(format!("{name:<5} "), style), Span::raw(line)])
        });

        lines.chain([Line::default()]).collect()
    }
}

struct Chat {
    widget: Botijo,
    bot: BotijoState,
    mind: Mind,
    messages: Vec<Message>,
    draft: String,
    cursor: Position,
}

/// Breaks a text into lines of some columns.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];

    for word in text.split(' ') {
        let line = lines.last_mut().expect("there is always one");

        if line.is_empty() {
            line.push_str(word);
        } else if Span::raw(line.as_str()).width() + 1 + Span::raw(word).width() <= width {
            *line += " ";
            *line += word;
        } else {
            lines.push(word.to_owned());
        }
    }

    lines
}

fn answer_to(question: &str) -> (&'static str, State) {
    let question = question.to_lowercase();
    let words: Vec<&str> = question.split(|letter: char| !letter.is_alphabetic()).collect();

    ANSWERS
        .iter()
        .find(|(known, ..)| known.iter().any(|word| words.contains(word)))
        .map_or(DEFAULT, |(_, answer, state)| (*answer, *state))
}

impl Chat {
    fn new(profile: Profile) -> Self {
        let hello = "Hello! Write something, and look at me while you do it.".to_owned();
        let mut bot = BotijoState::new(Options::new(NAME).interactive(true).follow(true));

        bot.play(Gesture::Hop);

        Self {
            widget: widget(profile),
            bot,
            mind: Mind::Free,
            messages: vec![Message { is_ours: false, text: hello }],
            draft: String::new(),
            cursor: Position::ORIGIN,
        }
    }

    fn become_(&mut self, state: State) {
        let options = self.bot.options().clone().state(state);

        self.bot.update(options);
    }

    /// Looks at what is being written, or at whoever is there.
    fn attend(&mut self) {
        let is_listening = matches!(self.mind, Mind::Free) && !self.draft.is_empty();

        if is_listening {
            self.become_(State::Listening);
        }

        self.bot.look_at(is_listening.then_some(self.cursor));
    }

    fn write(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(letter) => self.draft.push(letter),
            KeyCode::Backspace => {
                self.draft.pop();

                if self.draft.is_empty() && matches!(self.mind, Mind::Free) {
                    self.become_(State::Idle);
                }
            }
            KeyCode::Enter if !self.draft.trim().is_empty() => {
                let text = mem::take(&mut self.draft).trim().to_owned();

                self.messages.push(Message { is_ours: true, text });
                self.mind = Mind::Thinking(THOUGHT);
                self.bot.set_level(None);
                self.become_(State::Thinking);
            }
            _ => {}
        }

        self.attend();
    }

    /// Starts to answer the last thing that it was told.
    fn answer(&mut self) {
        let question = self.messages.last().map_or("", |message| &message.text);
        let (answer, then) = answer_to(question);
        let words = answer.split_whitespace().rev().collect();

        self.messages.push(Message { is_ours: false, text: String::new() });
        self.mind = Mind::Speaking { words, left: 0.0, then };
        self.become_(State::Speaking);
    }

    fn think(&mut self, seconds: f64) -> bool {
        match &mut self.mind {
            Mind::Free => false,
            Mind::Thinking(left) => {
                *left -= seconds;

                if *left <= 0.0 {
                    self.answer();
                }

                false
            }
            Mind::Speaking { words, left, then } => {
                *left -= seconds;

                if *left > 0.0 {
                    return false;
                }

                let (word, then) = (words.pop(), *then);

                *left = WORD;
                self.say(word, then);
                true
            }
        }
    }

    /// Says one more word, or nothing else if there are no more.
    fn say(&mut self, word: Option<&str>, then: State) {
        let Some(word) = word else {
            self.mind = Mind::Free;
            self.bot.set_level(None);
            self.become_(then);
            self.attend();
            return;
        };

        if let Some(message) = self.messages.last_mut() {
            message.text += if message.text.is_empty() { "" } else { " " };
            message.text += word;
        }

        // Long words are louder, and the last one of a phrase fades away.
        let level = if word.ends_with(['.', ',', '?', '!']) { 0.2 } else { 0.45 };

        self.bot.set_level((level + word.len() as f64 * 0.07).min(1.0));
    }

    fn draw_messages(&self, frame: &mut Frame, area: Rect) {
        let width = usize::from(area.width).saturating_sub(6);
        let mut lines: Vec<Line> =
            self.messages.iter().flat_map(|message| message.lines(width)).collect();
        // The last ones are always in sight.
        let hidden = lines.len().saturating_sub(area.height.into());

        frame.render_widget(Paragraph::new(lines.split_off(hidden)), area);
    }
}

impl App for Chat {
    fn draw(&mut self, frame: &mut Frame) {
        let [body, input, keys] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(3), Constraint::Length(1)])
                .areas(frame.area());
        let side = (body.width * 2 / 5).min(36);
        let [face, _, messages] = Layout::horizontal([
            Constraint::Length(side),
            Constraint::Length(2),
            Constraint::Fill(1),
        ])
        .areas(body);
        let frame_of_input = Block::bordered().border_type(BorderType::Rounded).border_style(DIM);
        let text = frame_of_input.inner(input);
        let room = usize::from(text.width).saturating_sub(3);
        let start = self.draft.chars().count().saturating_sub(room);
        let draft: String = self.draft.chars().skip(start).collect();

        self.cursor = Position::new(text.x + 2 + Span::raw(&*draft).width() as u16, text.y);
        self.draw_messages(frame, messages);
        frame.render_stateful_widget(&self.widget, face, &mut self.bot);
        frame.render_widget(frame_of_input, input);
        frame.render_widget(Line::from(vec![Span::styled("› ", DIM), draft.into()]), text);
        frame.render_widget(Line::styled(" enter send   esc quit", DIM), keys);
        frame.set_cursor_position(self.cursor);
    }

    fn handle(&mut self, event: &Event) -> bool {
        match event {
            Event::Key(key) if is_interrupt(*key) || key.code == KeyCode::Esc => return false,
            Event::Key(key) if key.code == KeyCode::Enter && self.draft == "q" => return false,
            Event::Key(key) if !key.is_release() => self.write(*key),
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
        self.think(elapsed.as_secs_f64()) | self.bot.advance(elapsed)
    }
}

fn main() -> io::Result<()> {
    live(&mut Chat::new(ask_terminal(Duration::from_millis(500))))
}
