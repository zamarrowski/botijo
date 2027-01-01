use std::env;

use super::{blocks::Blocks, colors::Colors};
use crate::core::color::Rgb;

/// The questions that a terminal understands. It writes the others, or a part of
/// them, on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Questions {
    None,
    /// All but the one about its colours, as GNU screen does.
    Most,
    All,
}

/// What a terminal can show, as far as it is known.
///
/// [`Profile::from_env`] takes it from the environment, which says little over
/// SSH. Terminals also answer questions, and that is how to know the colour
/// behind the text. Write the [`questions`](Self::questions) to the terminal in
/// raw mode, and give everything it answers to [`hear`](Self::hear):
///
/// ```no_run
/// use std::io::{self, Read, Write};
/// use botijo::terminal::{CellPainter, Profile};
///
/// let mut profile = Profile::from_env();
/// let mut replies = Vec::new();
///
/// if profile.is_talkative() {
///     io::stdout().write_all(profile.questions().as_bytes())?;
///     io::stdout().flush()?;
///
///     while !profile.hear(&replies) {
///         let mut byte = [0];
///
///         io::stdin().read_exact(&mut byte)?; // Better with a time limit.
///         replies.extend(byte);
///     }
/// }
///
/// let painter = CellPainter::new().profile(&profile);
/// # io::Result::Ok(())
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Profile {
    /// The finest blocks that it is known to draw well.
    pub blocks: Blocks,
    /// The colours it has, or none if somebody asked for that.
    pub colors: Colors,
    /// The colour behind its text.
    pub background: Option<Rgb>,
    /// The colour of its text.
    pub text: Option<Rgb>,
    /// How many pixels a cell has, across and down.
    pub cell_size: Option<[u16; 2]>,
    /// Whether it can show real pictures among its text, with the placeholders
    /// of the graphics protocol of Kitty.
    pub pictures: bool,
    /// Whether it is tmux inside of another terminal. What is only for that one
    /// has to be wrapped, and tmux lets it through with `allow-passthrough`.
    pub tmux: bool,
    /// Its name and its version, as it gives them.
    pub name: Option<String>,
    understands: Questions,
}

/// What is known of a terminal by its name: from which version on, and the
/// blocks that it draws without the help of a font. All of them have all colours.
struct Known {
    name: &'static str,
    since: [u32; 2],
    blocks: Blocks,
    pictures: bool,
}

/// The newest versions come first.
const KNOWN: [Known; 12] = [
    Known { name: "ghostty", since: [0, 0], blocks: Blocks::Octant, pictures: true },
    Known { name: "kitty", since: [0, 40], blocks: Blocks::Octant, pictures: true },
    Known { name: "kitty", since: [0, 28], blocks: Blocks::Sextant, pictures: true },
    Known { name: "kitty", since: [0, 0], blocks: Blocks::Sextant, pictures: false },
    Known { name: "foot", since: [1, 20], blocks: Blocks::Octant, pictures: false },
    Known { name: "foot", since: [0, 0], blocks: Blocks::Sextant, pictures: false },
    Known { name: "vte", since: [8000, 0], blocks: Blocks::Octant, pictures: false },
    Known { name: "vte", since: [0, 0], blocks: Blocks::Sextant, pictures: false },
    Known { name: "wezterm", since: [20_260_101, 0], blocks: Blocks::Octant, pictures: false },
    Known { name: "wezterm", since: [0, 0], blocks: Blocks::Sextant, pictures: false },
    Known { name: "konsole", since: [0, 0], blocks: Blocks::Sextant, pictures: false },
    Known { name: "alacritty", since: [0, 0], blocks: Blocks::Sextant, pictures: false },
];

/// What `TERM` and `TERM_PROGRAM` are in terminals with all colours.
const COLORFUL: [&str; 14] = [
    "ghostty",
    "kitty",
    "foot",
    "alacritty",
    "wezterm",
    "contour",
    "rio",
    "direct",
    "iterm",
    "vscode",
    "hyper",
    "mintty",
    "tabby",
    "warp",
];

/// Asks for the background that it has just been given, to see whether it knows
/// that colour.
const COLOR_QUESTION: &str = "\x1b[48;2;1;2;3m\x1bP$qm\x1b\\\x1b[m";
/// What it answers if it does.
const PROBE: [&str; 5] = ["48", "2", "1", "2", "3"];
/// The colours of the background and of the text, its name, and the size of a
/// cell. Every terminal answers the last one.
const QUESTIONS: &str = "\x1b]11;?\x1b\\\x1b]10;?\x1b\\\x1b[>q\x1b[16t\x1b[c";

/// The numbers of a version, such as `1.3.1` or `20240203-110809`.
fn version_in(text: &str) -> [u32; 2] {
    let mut numbers = text
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().unwrap_or(u32::MAX));

    [numbers.next().unwrap_or(0), numbers.next().unwrap_or(0)]
}

/// A colour as terminals write it, such as `rgb:1e1e/1e1e/2e2e`. Each channel has
/// from one to four digits.
fn color_in(text: &str) -> Option<Rgb> {
    let (_, channels) = text.split_once("rgb").and_then(|(_, rest)| rest.split_once(':'))?;
    let mut channels = channels.split('/').map(|digits| {
        let value = u32::from_str_radix(digits, 16).ok()?;
        let most = 16_u32.checked_pow(digits.len() as u32)? - 1;

        u8::try_from((value * 255 + most / 2) / most).ok()
    });

    Some(Rgb(channels.next()??, channels.next()??, channels.next()??))
}

/// What goes between two marks.
fn between<'a>(text: &'a str, start: &str, ends: &[&str]) -> Option<&'a str> {
    let (_, rest) = text.split_once(start)?;
    let end = ends.iter().filter_map(|end| rest.find(end)).min()?;

    Some(&rest[..end])
}

impl Default for Profile {
    /// A terminal like most of them, with all colours. It draws half blocks.
    fn default() -> Self {
        Self {
            blocks: Blocks::default(),
            colors: Colors::default(),
            background: None,
            text: None,
            cell_size: None,
            pictures: false,
            tmux: false,
            name: None,
            understands: Questions::All,
        }
    }
}

/// Where a string for the terminal ends.
const ENDS: [&str; 2] = ["\x1b\\", "\x07"];

impl Profile {
    /// What the environment says: `TERM`, `COLORTERM`, `NO_COLOR` and a few more.
    pub fn from_env() -> Self {
        Self::from_variables(|name| env::var(name).ok().filter(|value| !value.is_empty()))
    }

    fn from_variables(get: impl Fn(&str) -> Option<String>) -> Self {
        let term = get("TERM").unwrap_or_default().to_lowercase();
        let program = get("TERM_PROGRAM").unwrap_or_default().to_lowercase();
        let has = |name: &str| term.contains(name) || program.contains(name);
        let is_modern = get("WT_SESSION").is_some();
        let tmux = get("TMUX").is_some();
        // Each of them may run inside of the other. Over SSH only this name is left.
        let is_screen = !term.starts_with("tmux")
            && (get("STY").is_some() || (!tmux && term.starts_with("screen")));
        let has_all = get("COLORTERM")
            .is_some_and(|value| ["truecolor", "24bit"].contains(&&*value))
            || COLORFUL.into_iter().any(has);

        let colors = if get("NO_COLOR").is_some() || term == "dumb" {
            Colors::None
        // It makes others out of the numbers of those that it does not have.
        } else if is_screen {
            Colors::Ansi256
        // Tmux turns them into those that its own terminal has.
        } else if has_all || is_modern || tmux || cfg!(windows) {
            Colors::True
        } else if term.is_empty() {
            Colors::None
        } else if term.contains("256") {
            Colors::Ansi256
        } else {
            Colors::Ansi16
        };
        // The consoles of Linux and of old versions of Windows have few symbols.
        let is_simple = match &*term {
            "" => !is_modern,
            term => ["linux", "dumb"].contains(&term),
        };
        let blocks = if is_simple { Blocks::Half } else { Blocks::Quadrant };
        let known = KNOWN.iter().rfind(|known| !is_screen && has(known.name));
        let blocks = known.map_or(blocks, |known| known.blocks);

        let understands = match (is_simple, is_screen) {
            (true, _) => Questions::None,
            (_, true) => Questions::Most,
            _ => Questions::All,
        };

        Self { blocks, colors, tmux, understands, ..Self::default() }
    }

    /// Whether it makes sense to ask it anything. The simplest terminals would
    /// write the questions on the screen.
    pub fn is_talkative(&self) -> bool {
        self.understands != Questions::None
    }

    /// What to write to the terminal to know it better. It shows nothing on the
    /// screen, and every terminal answers the last question.
    pub fn questions(&self) -> String {
        let color = if self.understands == Questions::All { COLOR_QUESTION } else { "" };

        [color, QUESTIONS].concat()
    }

    /// Takes note of what the terminal has answered, given everything that it has
    /// said so far. It tells whether that was the last answer.
    pub fn hear(&mut self, replies: &[u8]) -> bool {
        let replies = String::from_utf8_lossy(replies);
        let color_of = |code| between(&replies, code, &ENDS).and_then(color_in);

        self.background = color_of("\x1b]11;").or(self.background);
        self.text = color_of("\x1b]10;").or(self.text);

        if let Some(name) = between(&replies, "\x1bP>|", &ENDS) {
            // A terminal that was opened from tmux has its variables too.
            self.tmux &= name.to_lowercase().starts_with("tmux");
            self.meet(name);
        }

        if self.colors != Colors::None && between(&replies, "\x1bP1$r", &ENDS).is_some_and(is_probe)
        {
            self.colors = Colors::True;
        }

        if let Some(size) = between(&replies, "\x1b[6;", &["t"]) {
            let mut lengths =
                size.split(';').map(|length| length.parse().ok().filter(|at| *at > 0));

            if let (Some(Some(height)), Some(Some(width))) = (lengths.next(), lengths.next()) {
                self.cell_size = Some([width, height]);
            }
        }

        between(&replies, "\x1b[?", &["c"]).is_some()
    }

    /// Takes note of the name of the terminal, such as `ghostty 1.3.1` or
    /// `kitty(0.45.0)`. What is known of it depends on its version.
    ///
    /// Inside of tmux it is the name of tmux. The one of the terminal around it
    /// is what `tmux display-message -p '#{client_termtype}'` prints.
    pub fn meet(&mut self, name: &str) {
        let lowercase = name.to_lowercase();
        let version = version_in(&lowercase);
        let known =
            KNOWN.iter().find(|known| lowercase.contains(known.name) && version >= known.since);

        if let Some(known) = known {
            self.blocks = known.blocks;
            self.pictures = known.pictures;
        }

        // Tmux takes any colour, and turns it into one that its terminal has.
        if (known.is_some() || lowercase.starts_with("tmux")) && self.colors != Colors::None {
            self.colors = Colors::True;
        }

        self.name = Some(name.to_owned());
    }
}

/// Whether the colour that the terminal says to be using is the one it was given.
fn is_probe(reply: &str) -> bool {
    let parts: Vec<&str> = reply
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .collect();

    parts.windows(PROBE.len()).any(|part| part == PROBE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_of(variables: &[(&str, &str)]) -> Profile {
        Profile::from_variables(|name| {
            variables.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
        })
    }

    #[cfg(unix)]
    fn colors_of(variables: &[(&str, &str)]) -> Colors {
        profile_of(variables).colors
    }

    /// What real terminals have answered.
    const GHOSTTY: &str = "\x1b]11;rgb:2020/2020/2020\x1b\\\x1b]10;rgb:e0e0/e0e0/e0e0\x1b\\\
        \x1bP1$r0;48:2::1:2:3m\x1b\\\x1bP>|ghostty 1.3.1\x1b\\\x1b[6;19;10t\x1b[?62;22;52c";

    #[test]
    #[cfg(unix)]
    fn should_take_the_colours_from_the_environment() {
        let term = |term| ("TERM", term);

        assert_eq!(colors_of(&[term("xterm-256color")]), Colors::Ansi256);
        assert_eq!(colors_of(&[term("xterm-256color"), ("COLORTERM", "truecolor")]), Colors::True);
        assert_eq!(colors_of(&[term("xterm-256color"), ("TMUX", "/tmp/x")]), Colors::True);
        assert_eq!(colors_of(&[term("xterm-ghostty")]), Colors::True);
        assert_eq!(colors_of(&[term("linux")]), Colors::Ansi16);
        assert_eq!(colors_of(&[term("dumb")]), Colors::None);
        assert_eq!(colors_of(&[]), Colors::None);
        assert_eq!(colors_of(&[term("xterm-kitty"), ("NO_COLOR", "1")]), Colors::None);
    }

    #[test]
    fn should_not_take_gnu_screen_for_the_terminal_around_it() {
        let inside =
            |term| profile_of(&[("TERM", term), ("STY", "1.pts-0"), ("COLORTERM", "truecolor")]);

        for term in ["screen", "screen.xterm-256color", "screen.xterm-kitty"] {
            let profile = inside(term);

            assert_eq!((profile.colors, profile.blocks), (Colors::Ansi256, Blocks::Quadrant));
            assert!(!profile.questions().contains("\x1bP"), "{term}");
            // It may be at the other end of an SSH connection.
            assert_eq!(profile_of(&[("TERM", term)]).questions(), profile.questions());
        }

        // A tmux that somebody opened in there.
        assert_eq!(inside("tmux-256color").colors, Colors::True);
        assert!(profile_of(&[("TERM", "screen"), ("TMUX", "x")]).questions().contains("\x1bP"));
    }

    #[test]
    fn should_tell_tmux_from_a_terminal_opened_from_it() {
        for (name, is_tmux) in [("tmux 3.6", true), ("kitty(0.46.0)", false)] {
            let mut profile = profile_of(&[("TERM", "xterm-256color"), ("TMUX", "x")]);

            assert!(profile.tmux);
            profile.hear(format!("\x1bP>|{name}\x1b\\").as_bytes());
            assert_eq!((profile.tmux, profile.pictures), (is_tmux, !is_tmux), "{name}");
        }
    }

    #[test]
    fn should_only_talk_to_terminals_that_answer() {
        assert!(profile_of(&[("TERM", "xterm-256color")]).is_talkative());
        assert!(!profile_of(&[("TERM", "linux")]).is_talkative());
        assert!(!profile_of(&[("TERM", "dumb")]).is_talkative());
    }

    #[test]
    fn should_learn_from_the_answers() {
        let mut profile = profile_of(&[("TERM", "xterm-256color")]);

        assert!(profile.hear(GHOSTTY.as_bytes()));
        assert_eq!(profile.background, Some(Rgb(32, 32, 32)));
        assert_eq!(profile.text, Some(Rgb(224, 224, 224)));
        assert_eq!(profile.cell_size, Some([10, 19]));
        assert_eq!((profile.blocks, profile.colors), (Blocks::Octant, Colors::True));
        assert!(profile.pictures);
        assert_eq!(profile.name.as_deref(), Some("ghostty 1.3.1"));
    }

    #[test]
    fn should_wait_for_the_last_answer_wherever_it_is_cut() {
        for end in 0..GHOSTTY.len() {
            let mut profile = profile_of(&[("TERM", "xterm-256color")]);

            assert!(!profile.hear(&GHOSTTY.as_bytes()[..end]), "cut at {end}");
            assert!(profile.background.is_none_or(|color| color == Rgb(32, 32, 32)));
        }
    }

    #[test]
    fn should_not_get_colours_that_were_turned_off() {
        let mut profile = profile_of(&[("TERM", "xterm-256color"), ("NO_COLOR", "1")]);

        profile.hear(GHOSTTY.as_bytes());
        assert_eq!(profile.colors, Colors::None);
    }

    #[test]
    fn should_know_what_each_version_draws() {
        let of = |name: &str| {
            let mut profile = profile_of(&[("TERM", "xterm-256color")]);

            profile.meet(name);
            (profile.blocks, profile.pictures)
        };

        assert_eq!(of("kitty(0.45.0)"), (Blocks::Octant, true));
        assert_eq!(of("kitty(0.39.1)"), (Blocks::Sextant, true));
        assert_eq!(of("kitty(0.20.3)"), (Blocks::Sextant, false));
        assert_eq!(of("foot(1.25.0)"), (Blocks::Octant, false));
        assert_eq!(of("foot(1.16.2)"), (Blocks::Sextant, false));
        assert_eq!(of("WezTerm 20240203-110809-5046fc22"), (Blocks::Sextant, false));
        assert_eq!(of("WezTerm 20261005-054844-37254829"), (Blocks::Octant, false));
        assert_eq!(of("Konsole 25.12.3"), (Blocks::Sextant, false));
        assert_eq!(of("XTerm(407)"), (Blocks::Quadrant, false));
        assert_eq!(of("tmux 3.6"), (Blocks::Quadrant, false));
        assert_eq!(of(""), (Blocks::Quadrant, false));
    }

    #[test]
    fn should_know_who_has_all_colours_even_if_they_do_not_say_so() {
        for (name, colors) in [
            ("Konsole 25.12.3", Colors::True),
            ("tmux 3.6", Colors::True),
            ("XTerm(407)", Colors::Ansi256),
        ] {
            let mut profile = profile_of(&[("TERM", "xterm-256color")]);

            profile.meet(name);
            assert_eq!(profile.colors, colors, "{name}");
        }
    }

    #[test]
    fn should_read_colours_however_they_are_written() {
        assert_eq!(color_in("rgb:ffff/8080/0000"), Some(Rgb(255, 128, 0)));
        assert_eq!(color_in("rgb:ff/80/00"), Some(Rgb(255, 128, 0)));
        assert_eq!(color_in("rgba:ffff/8080/0000/ffff"), Some(Rgb(255, 128, 0)));
        assert_eq!(color_in("rgb:f/8/0"), Some(Rgb(255, 136, 0)));

        for odd in ["", "rgb:", "rgb:12", "rgb:zz/00/00", "rgb:fffffffff/0/0", "rgb:é/0/0"] {
            assert_eq!(color_in(odd), None, "{odd}");
        }
    }

    #[test]
    fn should_survive_nonsense() {
        let mut profile = profile_of(&[("TERM", "xterm")]);

        for odd in
            ["\x1b[6;0;0t", "\x1b[6;t", "\x1bP>|", "\x1b]11;\x07", "hello", "\x1b[?", "é\x1b"]
        {
            assert!(!profile.hear(odd.as_bytes()), "{odd:?}");
        }

        assert!(!profile.hear(&[0xff, 0x1b, b'[', 0xfe]));
        assert_eq!((profile.cell_size, profile.background), (None, None));
    }
}
