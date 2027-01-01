use std::{ffi::OsString, time::Duration};

use botijo::{
    Drawing, Options,
    terminal::{CellPainter, Profile},
};
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

/// Columns and rows of the bot.
pub(super) const BOT: [u16; 2] = [8, 4];
/// Columns before the bot, and between it and its words.
pub(super) const GAP: u16 = 2;
const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

/// How a command has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ending {
    Success,
    /// With an exit code other than zero.
    Failure(u8),
    /// Somebody has pressed Ctrl+C.
    Interrupted,
    /// By some other signal.
    Killed(&'static str),
}

impl Ending {
    /// What to say, if there is something wrong.
    fn problem(self) -> Option<String> {
        match self {
            Self::Success => None,
            Self::Failure(code) => Some(format!("exit code {code}")),
            Self::Interrupted => Some("interrupted".to_owned()),
            Self::Killed(signal) => Some(format!("stopped by {signal}")),
        }
    }
}

/// A command as it was written, in one line and without anything that a terminal
/// would not write.
pub(super) fn title_of(command: &[OsString]) -> String {
    let words: Vec<_> = command.iter().map(|word| word.to_string_lossy()).collect();
    let text = words.join(" ").replace(|letter: char| letter.is_control(), " ");

    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A time that can be read at a glance, in whole seconds while it runs.
fn time_of(elapsed: Duration, is_over: bool) -> String {
    let seconds = elapsed.as_secs();

    match seconds {
        0..MINUTE if is_over => format!("{:.1} s", elapsed.as_secs_f64()),
        0..MINUTE => format!("{seconds} s"),
        MINUTE..HOUR => format!("{} min {:02} s", seconds / MINUTE, seconds % MINUTE),
        _ => format!("{} h {:02} min", seconds / HOUR, seconds % HOUR / MINUTE),
    }
}

/// A text that fits in some columns. It may be very long, and this happens on
/// each frame, so it does not look at the rest of it.
fn cut(text: &str, columns: usize) -> String {
    let mut short = String::new();
    let mut width = 0;
    // What there is room for, next to the sign that there is more.
    let mut most = 0;

    for letter in Span::raw(text).styled_graphemes(Style::new()) {
        width += Span::raw(letter.symbol).width();

        if width > columns {
            short.truncate(most);
            short.truncate(short.trim_end().len());
            return short + "…";
        }

        short += letter.symbol;

        if width < columns {
            most = short.len();
        }
    }

    short
}

/// What is next to the bot while the command works: what it is, for how long,
/// and maybe the last thing that it has said.
pub(super) fn working(
    title: &str,
    elapsed: Duration,
    said: Option<&str>,
    columns: u16,
) -> [Line<'static>; 2] {
    let faint = Style::new().add_modifier(Modifier::DIM);
    let time = time_of(elapsed, false);
    let text = match said {
        Some(said) if !said.is_empty() => format!("{time} · {said}"),
        _ => time,
    };

    [name_of(title, columns), Line::styled(cut(&text, columns.into()), faint)]
}

/// The same once it has ended.
pub(super) fn over(
    title: &str,
    elapsed: Duration,
    ending: Ending,
    columns: u16,
    has_colors: bool,
) -> [Line<'static>; 2] {
    let time = Span::raw(time_of(elapsed, true));
    let style = |color| if has_colors { Style::new().fg(color) } else { Style::new() };
    let line = match ending.problem() {
        None => vec![Span::styled("✓ ", style(Color::Green)), time],
        Some(problem) => {
            vec![Span::styled(format!("✗ {problem}"), style(Color::Red)), Span::raw(" · "), time]
        }
    };

    [name_of(title, columns), Line::from(line)]
}

fn name_of(title: &str, columns: u16) -> Line<'static> {
    Line::styled(cut(title, columns.into()), Style::new().add_modifier(Modifier::BOLD))
}

/// A line as text that any terminal understands.
fn text_of(line: &Line) -> String {
    let paint = |span: &Span| {
        let style = line.style.patch(span.style);
        let codes: Vec<&str> = [
            (style.add_modifier.contains(Modifier::BOLD), "1"),
            (style.add_modifier.contains(Modifier::DIM), "2"),
            (style.fg == Some(Color::Green), "32"),
            (style.fg == Some(Color::Red), "31"),
        ]
        .into_iter()
        .filter_map(|(is_on, code)| is_on.then_some(code))
        .collect();

        match codes.as_slice() {
            [] => span.content.to_string(),
            codes => format!("\x1b[{}m{}\x1b[m", codes.join(";"), span.content),
        }
    };

    line.iter().map(paint).collect()
}

/// The bot as text, with its words next to it.
pub(super) fn picture(bot: &Options, profile: &Profile, words: &[Line; 2]) -> String {
    let mut painter = CellPainter::new().profile(profile);
    let [columns, rows] = BOT;
    let drawing = Drawing::still(&bot.clone().size(painter.size_in(columns, rows)));
    let picture = painter.paint(&drawing, columns, rows).to_string();
    let gap = " ".repeat(GAP.into());
    let line = |(row, line): (usize, &str)| {
        let words = row.checked_sub(1).and_then(|row| words.get(row)).map(text_of);

        [&gap, line, &gap, &words.unwrap_or_default()].concat().trim_end().to_owned() + "\r\n"
    };

    picture.lines().enumerate().map(line).collect()
}

/// The same where there is no place for a bot.
pub(super) fn summary(words: &[Line; 2]) -> String {
    format!("{}  {}\r\n", text_of(&words[0]), text_of(&words[1]))
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn seconds(seconds: f64) -> Duration {
        Duration::from_secs_f64(seconds)
    }

    #[test]
    fn should_write_times_that_read_at_a_glance() {
        assert_eq!(time_of(seconds(7.94), false), "7 s");
        assert_eq!(time_of(seconds(7.94), true), "7.9 s");
        assert_eq!(time_of(seconds(65.0), true), "1 min 05 s");
        assert_eq!(time_of(seconds(3_720.0), false), "1 h 02 min");
    }

    #[test]
    fn should_cut_what_does_not_fit() {
        assert_eq!(cut("cargo test", 10), "cargo test");
        assert_eq!(cut("cargo test", 9), "cargo te…");
        assert_eq!(cut("cargo test", 7), "cargo…");
        assert_eq!(cut("日本語", 5), "日本…");
        assert_eq!(cut("cargo", 1), "…");
        assert_eq!(cut("cargo", 0), "…");
        assert_eq!(cut("", 0), "");
    }

    #[test]
    fn should_not_take_longer_for_a_long_command() {
        // As many names of files as a command can have.
        let title = "src/some/file.ts ".repeat(100_000);
        let start = Instant::now();

        for _ in 0..1000 {
            assert_eq!(cut(&title, 20), "src/some/file.ts sr…");
        }

        assert!(start.elapsed() < seconds(5.0));
    }

    #[test]
    fn should_say_how_it_has_ended() {
        let line =
            |ending, has_colors| text_of(&over("make", seconds(1.25), ending, 40, has_colors)[1]);

        assert_eq!(line(Ending::Success, false), "✓ 1.2 s");
        assert_eq!(line(Ending::Success, true), "\x1b[32m✓ \x1b[m1.2 s");
        assert_eq!(line(Ending::Failure(101), false), "✗ exit code 101 · 1.2 s");
        assert_eq!(line(Ending::Interrupted, false), "✗ interrupted · 1.2 s");
        assert_eq!(line(Ending::Killed("SIGKILL"), false), "✗ stopped by SIGKILL · 1.2 s");
    }

    #[test]
    fn should_write_a_command_in_one_line() {
        let command = ["sh", "-c", "one\n  two\x1b[31m"].map(OsString::from);

        assert_eq!(title_of(&command), "sh -c one two [31m");
    }

    #[test]
    fn should_show_the_last_thing_said() {
        let [name, status] = working("make", seconds(3.0), Some("linking"), 40);

        assert_eq!(text_of(&name), "\x1b[1mmake\x1b[m");
        assert_eq!(status.to_string(), "3 s · linking");
    }
}
