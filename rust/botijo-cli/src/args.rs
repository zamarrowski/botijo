use std::{ffi::OsString, fmt::Display, ops::RangeInclusive, path::PathBuf, str::FromStr};

use botijo::{
    Badge, Eyes, Finish, Gesture, Options, Rgb, Shape, State, UnknownName,
    terminal::{Blocks, Colors},
};
use lexopt::Arg;

use crate::{
    help::Topic,
    words::{Kind, explain},
};

/// What somebody has asked for.
#[derive(Debug, PartialEq)]
pub(crate) enum Command {
    Show(Show),
    Gallery(Gallery),
    Run(Run),
    Svg(Export),
    Png(Export),
    List(Option<Kind>),
    Help(Topic),
    Version,
}

/// Bots that are alive in the terminal.
#[derive(Debug, PartialEq)]
pub(crate) struct Show {
    pub(crate) bots: Vec<Options>,
    pub(crate) screen: Screen,
    /// How many columns each one takes.
    pub(crate) columns: Option<u16>,
    pub(crate) is_still: bool,
    pub(crate) seconds: Option<f64>,
    pub(crate) gesture: Option<Gesture>,
}

/// Everything there is to try.
#[derive(Debug, PartialEq)]
pub(crate) struct Gallery {
    pub(crate) bot: Options,
    pub(crate) screen: Screen,
}

/// A command and the bot that works with it.
#[derive(Debug, PartialEq)]
pub(crate) struct Run {
    pub(crate) bot: Options,
    pub(crate) screen: Screen,
    pub(crate) command: Vec<OsString>,
    pub(crate) is_quiet: bool,
    pub(crate) has_bell: bool,
}

/// A picture to save.
#[derive(Debug, PartialEq)]
pub(crate) struct Export {
    pub(crate) bot: Options,
    pub(crate) output: Option<PathBuf>,
    pub(crate) is_animated: bool,
}

/// What somebody knows better than we do about the terminal.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Screen {
    pub(crate) blocks: Option<Blocks>,
    pub(crate) colors: Option<Colors>,
    pub(crate) background: Ground,
    /// How many frames it draws each second.
    pub(crate) fps: Option<u32>,
    /// Whether to draw with real pixels where that is possible.
    pub(crate) has_pixels: bool,
}

/// The colour behind the text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Ground {
    /// The terminal knows.
    #[default]
    Asked,
    /// Nobody does.
    Unknown,
    Known(Rgb),
}

/// Why it cannot be done, for whoever wrote it.
pub(crate) type Problem = String;

const COMMANDS: [&str; 7] = ["show", "gallery", "run", "svg", "png", "list", "help"];
const LOOK: [&str; 7] = ["state", "finish", "shape", "color", "eyes", "badge", "speed"];
const SCREEN: [&str; 4] = ["blocks", "colors", "background", "fps"];
/// The name of a bot when nobody gives one.
const NAME: &str = "ada";
/// From the smallest bot that has a face to wider than any screen.
const COLUMNS: RangeInclusive<u16> = 4..=500;
const PIXELS: RangeInclusive<u32> = 8..=4096;
const SPEEDS: RangeInclusive<f64> = 0.05..=20.0;
/// No terminal shows more than this.
const FRAMES: RangeInclusive<u32> = 1..=120;
/// An hour is a long time to look at a bot.
const SECONDS: RangeInclusive<f64> = 0.0..=86_400.0;
/// Width of a file, in pixels.
const SIDE: u32 = 256;

/// One of the things written after `botijo`.
enum Word {
    /// An option with its name, without dashes.
    Option(String),
    Name(String),
}

/// Reads them one by one.
struct Reader(lexopt::Parser);

impl Reader {
    fn next(&mut self) -> Result<Option<Word>, Problem> {
        Ok(match self.0.next().map_err(|error| error.to_string())? {
            None => None,
            Some(Arg::Value(name)) => Some(Word::Name(text_of(name)?)),
            Some(Arg::Long(name)) => Some(Word::Option(name.to_owned())),
            Some(Arg::Short(letter)) => Some(Word::Option(match letter {
                's' => "state".to_owned(),
                'o' => "output".to_owned(),
                'q' => "quiet".to_owned(),
                'h' => "help".to_owned(),
                'V' => "version".to_owned(),
                other => other.to_string(),
            })),
        })
    }

    /// What comes after an option, or after its `=`.
    fn value(&mut self, option: &str) -> Result<String, Problem> {
        let value = self.0.value().map_err(|_| format!("--{option} needs something after it"))?;

        text_of(value)
    }

    fn named<T: FromStr<Err = UnknownName>>(
        &mut self,
        option: &str,
        among: &[&str],
    ) -> Result<T, Problem> {
        let word = self.value(option)?;

        word.parse().map_err(|problem| explain(problem, &word, among))
    }

    fn number<T: FromStr + PartialOrd + Display>(
        &mut self,
        option: &str,
        range: &RangeInclusive<T>,
    ) -> Result<T, Problem> {
        let word = self.value(option)?;

        word.parse().ok().filter(|number| range.contains(number)).ok_or_else(|| {
            format!("--{option} is a number from {} to {}, not {word}", range.start(), range.end())
        })
    }

    fn color(&mut self, option: &str) -> Result<Rgb, Problem> {
        let word = self.value(option)?;

        word.parse().map_err(|problem| explain(problem, &word, &Kind::Colors.words()))
    }
}

fn text_of(value: OsString) -> Result<String, Problem> {
    value.into_string().map_err(|value| format!("{} is not text", value.display()))
}

/// Explains that a command does not have an option.
fn unknown(option: &str, known: &[&[&str]]) -> Problem {
    let dashes = if option.chars().count() > 1 { "--" } else { "-" };
    let problem = format!("there is no option {dashes}{option} here");
    let known = known.concat();

    match crate::words::closest(option, &known) {
        Some(known) => format!("{problem}. Did you mean --{known}?"),
        None => problem,
    }
}

/// Applies an option about what a bot looks like, if it is one.
fn apply(bot: &mut Options, option: &str, reader: &mut Reader) -> Result<bool, Problem> {
    let look = bot.clone();

    *bot = match option {
        "state" => look.state(reader.named::<State>(option, &Kind::States.words())?),
        "finish" => look.finish(reader.named::<Finish>(option, &Kind::Finishes.words())?),
        "shape" => look.shape(reader.named::<Shape>(option, &Kind::Shapes.words())?),
        "color" => look.color(reader.color(option)?),
        "eyes" => look.eyes(reader.named::<Eyes>(option, &Kind::Eyes.words())?),
        "badge" => look.badge(reader.named::<Badge>(option, &Kind::Badges.words())?),
        "speed" => look.speed(reader.number(option, &SPEEDS)?),
        _ => return Ok(false),
    };

    Ok(true)
}

impl Screen {
    /// Applies an option about the terminal, if it is one.
    fn apply(&mut self, option: &str, reader: &mut Reader) -> Result<bool, Problem> {
        match option {
            "blocks" => {
                let names: Vec<_> = Blocks::ALL.iter().map(|blocks| blocks.name()).collect();

                self.blocks = Some(reader.named(option, &names)?);
            }
            "colors" => {
                let names: Vec<_> = Colors::ALL.iter().map(|colors| colors.name()).collect();

                self.colors = Some(reader.named(option, &names)?);
            }
            "background" => {
                let word = reader.value(option)?;
                let color = || {
                    word.parse().map_err(|problem| explain(problem, &word, &Kind::Colors.words()))
                };

                self.background =
                    if word == "none" { Ground::Unknown } else { Ground::Known(color()?) };
            }
            "fps" => self.fps = Some(reader.number(option, &FRAMES)?),
            _ => return Ok(false),
        }

        Ok(true)
    }
}

/// Puts a name to a look.
fn called(look: &Options, names: &[String]) -> Options {
    look.clone().name(names.first().map_or(NAME, String::as_str))
}

/// At most one name makes sense.
fn single(names: &[String], command: &str) -> Result<(), Problem> {
    match names {
        [_, second, ..] => Err(format!("{command} takes one bot, and {second} is another one")),
        _ => Ok(()),
    }
}

fn show(reader: &mut Reader, first: Option<Word>) -> Result<Command, Problem> {
    const OWN: [&str; 5] = ["size", "still", "for", "gesture", "pixels"];

    let mut look = Options::default();
    let mut names = Vec::new();
    let mut show = Show {
        bots: Vec::new(),
        screen: Screen::default(),
        columns: None,
        is_still: false,
        seconds: None,
        gesture: None,
    };
    let mut next = first;

    while let Some(word) = next.take().map_or_else(|| reader.next(), |word| Ok(Some(word)))? {
        match word {
            Word::Name(name) => names.push(name),
            Word::Option(option) => match option.as_str() {
                "help" => return Ok(Command::Help(Topic::Show)),
                "version" => return Ok(Command::Version),
                "size" => show.columns = Some(reader.number("size", &COLUMNS)?),
                "still" => show.is_still = true,
                "pixels" => show.screen.has_pixels = true,
                "for" => show.seconds = Some(reader.number("for", &SECONDS)?),
                "gesture" => {
                    show.gesture = Some(reader.named("gesture", &Kind::Gestures.words())?);
                }
                option => {
                    if !apply(&mut look, option, reader)? && !show.screen.apply(option, reader)? {
                        return Err(unknown(option, &[&OWN, &LOOK, &SCREEN]));
                    }
                }
            },
        }
    }

    if names.is_empty() {
        names.push(NAME.to_owned());
    }

    show.bots = names.into_iter().map(|name| look.clone().name(name)).collect();

    Ok(Command::Show(show))
}

fn gallery(reader: &mut Reader) -> Result<Command, Problem> {
    const OWN: [&str; 1] = ["pixels"];

    let mut look = Options::default();
    let mut screen = Screen::default();
    let mut names = Vec::new();

    while let Some(word) = reader.next()? {
        match word {
            Word::Name(name) => names.push(name),
            Word::Option(option) if option == "help" => return Ok(Command::Help(Topic::Gallery)),
            Word::Option(option) if option == "pixels" => screen.has_pixels = true,
            Word::Option(option) => {
                if !apply(&mut look, &option, reader)? && !screen.apply(&option, reader)? {
                    return Err(unknown(&option, &[&OWN, &LOOK, &SCREEN]));
                }
            }
        }
    }

    single(&names, "gallery")?;

    Ok(Command::Gallery(Gallery { bot: called(&look, &names), screen }))
}

fn run(reader: &mut Reader) -> Result<Command, Problem> {
    const OWN: [&str; 3] = ["quiet", "bell", "name"];

    let mut look = Options::default().state(State::Working);
    let mut screen = Screen::default();
    let mut name = None;
    let [mut is_quiet, mut has_bell] = [false; 2];

    while let Some(word) = reader.next()? {
        match word {
            // From here on, everything belongs to the command.
            Word::Name(program) => {
                let rest = reader.0.raw_args().map_err(|error| error.to_string())?;
                let command: Vec<OsString> =
                    [OsString::from(&program)].into_iter().chain(rest).collect();
                let bot = look.name(name.unwrap_or_else(|| file_name(&program)));

                return Ok(Command::Run(Run { bot, screen, command, is_quiet, has_bell }));
            }
            Word::Option(option) => match option.as_str() {
                "help" => return Ok(Command::Help(Topic::Run)),
                "quiet" => is_quiet = true,
                "bell" => has_bell = true,
                "name" => name = Some(reader.value("name")?),
                option => {
                    if !apply(&mut look, option, reader)? && !screen.apply(option, reader)? {
                        return Err(unknown(option, &[&OWN, &LOOK, &SCREEN]));
                    }
                }
            },
        }
    }

    Err("run needs a command, as in: botijo run -- cargo test".to_owned())
}

/// A program without the folders it is in.
pub(crate) fn file_name(program: &str) -> String {
    program.rsplit('/').find(|part| !part.is_empty()).unwrap_or(program).to_owned()
}

fn export(
    reader: &mut Reader,
    command: &str,
    wrap: fn(Export) -> Command,
) -> Result<Command, Problem> {
    const OWN: [&str; 4] = ["size", "output", "shadow", "animated"];

    let can_move = command == "svg";
    let own = if can_move { &OWN[..] } else { &OWN[..3] };
    let mut look = Options::default().size(SIDE.into());
    let mut names = Vec::new();
    let mut output = None;
    let mut is_animated = false;

    while let Some(word) = reader.next()? {
        match word {
            Word::Name(name) => names.push(name),
            Word::Option(option) => match option.as_str() {
                "help" => return Ok(Command::Help(Topic::Files)),
                "size" => look = look.size(reader.number("size", &PIXELS)?.into()),
                "shadow" => look = look.shadow(true),
                "animated" if can_move => is_animated = true,
                "output" => {
                    output = Some(reader.value("output")?).filter(|path| path != "-");
                }
                option => {
                    if !apply(&mut look, option, reader)? {
                        return Err(unknown(option, &[own, &LOOK]));
                    }
                }
            },
        }
    }

    single(&names, command)?;

    let output = output.map(PathBuf::from);

    Ok(wrap(Export { bot: called(&look, &names), output, is_animated }))
}

fn list(reader: &mut Reader) -> Result<Command, Problem> {
    let mut names = Vec::new();

    while let Some(word) = reader.next()? {
        match word {
            Word::Name(name) => names.push(name),
            Word::Option(option) if option == "help" => return Ok(Command::Help(Topic::List)),
            Word::Option(option) => return Err(unknown(&option, &[])),
        }
    }

    match names.as_slice() {
        [] => Ok(Command::List(None)),
        [name] => Kind::named(name).map(|kind| Command::List(Some(kind))).ok_or_else(|| {
            explain(format!("there is no list of {name}"), name, &Kind::ALL.map(Kind::name))
        }),
        [_, second, ..] => Err(format!("list takes one kind, and {second} is another one")),
    }
}

fn help(reader: &mut Reader) -> Result<Command, Problem> {
    match reader.next()? {
        Some(Word::Name(command)) => Topic::of(&command)
            .map(Command::Help)
            .ok_or_else(|| explain(format!("there is no command {command}"), &command, &COMMANDS)),
        _ => Ok(Command::Help(Topic::All)),
    }
}

/// Turns the arguments of the program into what has to be done.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, Problem> {
    let mut reader = Reader(lexopt::Parser::from_args(args));
    let Some(first) = reader.next()? else { return Ok(Command::Help(Topic::All)) };

    match &first {
        Word::Option(option) if option == "help" => Ok(Command::Help(Topic::All)),
        Word::Name(name) => match name.as_str() {
            "show" => show(&mut reader, None),
            "gallery" => gallery(&mut reader),
            "run" => run(&mut reader),
            "svg" => export(&mut reader, "svg", Command::Svg),
            "png" => export(&mut reader, "png", Command::Png),
            "list" => list(&mut reader),
            "help" => help(&mut reader),
            _ => show(&mut reader, Some(first)),
        },
        Word::Option(_) => show(&mut reader, Some(first)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Command, Problem> {
        parse(line.split_whitespace().map(OsString::from))
    }

    fn shown(line: &str) -> Show {
        match read(line) {
            Ok(Command::Show(show)) => show,
            other => panic!("{line}: {other:?}"),
        }
    }

    #[test]
    fn should_give_the_same_look_to_all_the_bots_it_is_asked_for() {
        let show = shown("ada --state love grace --eyes dot");
        let look = Options::default().state(State::Love).eyes(Eyes::Dot);

        assert_eq!(show.bots, ["ada", "grace"].map(|name| look.clone().name(name)));
    }

    #[test]
    fn should_take_options_in_any_order_and_spelling() {
        let expected = shown("ada --state love --size 30");

        for line in ["--state=love --size=30 ada", "-s love ada --size 30", "-slove --size 30 ada"]
        {
            assert_eq!(shown(line), expected, "{line}");
        }
    }

    #[test]
    fn should_show_ada_if_it_only_gets_options() {
        assert_eq!(shown("--state love"), shown("ada --state love"));
    }

    #[test]
    fn should_let_a_bot_be_called_like_a_command() {
        assert_eq!(shown("show run").bots[0].name, "run");
    }

    #[test]
    fn should_believe_what_it_is_told_about_the_terminal() {
        let screen = |line| shown(line).screen;
        let told = screen("ada --blocks sextant --colors 256 --background #102030 --fps 60");

        assert_eq!(told.blocks, Some(Blocks::Sextant));
        assert_eq!(told.colors, Some(Colors::Ansi256));
        assert_eq!(told.background, Ground::Known(Rgb(16, 32, 48)));
        assert_eq!(told.fps, Some(60));
        assert_eq!(screen("ada --background none").background, Ground::Unknown);
        assert_eq!(screen("ada"), Screen::default());
    }

    #[test]
    fn should_use_real_pixels_only_when_asked_to() {
        assert!(shown("ada --pixels").screen.has_pixels);
        assert!(!shown("ada").screen.has_pixels);
        assert!(matches!(
            read("gallery ada --pixels"),
            Ok(Command::Gallery(gallery)) if gallery.screen.has_pixels
        ));
    }

    #[test]
    fn should_explain_what_it_does_not_understand() {
        for (line, hint) in [
            ("ada --state", "--state needs something"),
            ("ada --fps 0", "1 to 120"),
            ("ada --speed fast", "0.05 to 20"),
            ("ada --color gripe", "grape"),
            ("png ada grace", "one bot"),
            ("list shape colors", "one kind"),
            ("ada -z", "no option -z"),
            ("svg ada --blocks half", "no option --blocks"),
            ("png ada --animated", "no option --animated"),
            ("run --pixels -- ls", "no option --pixels"),
        ] {
            let problem = read(line).expect_err(line);

            assert!(problem.contains(hint), "{line}: {problem}");
        }
    }

    #[test]
    fn should_explain_itself_when_asked_to() {
        for (line, topic) in [
            ("", Topic::All),
            ("--help", Topic::All),
            ("-h", Topic::All),
            ("help run", Topic::Run),
            ("run --help", Topic::Run),
            ("ada --help", Topic::Show),
            ("png --help", Topic::Files),
        ] {
            assert_eq!(read(line), Ok(Command::Help(topic)), "{line}");
        }
    }
}
