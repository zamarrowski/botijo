/// What to explain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Topic {
    All,
    Show,
    Gallery,
    Run,
    Files,
    List,
}

const ALL: &str = "\
Simple avatars that feel alive. The same name always gives the same bot.

Usage:
  botijo NAME...          A living bot, or several, until you press a key
  botijo gallery          All there is to try, with the keyboard and the mouse
  botijo run COMMAND...   A bot that works while a command does
  botijo svg NAME         A picture as an SVG file
  botijo png NAME         A picture as a PNG file
  botijo list [KIND]      Names of states, finishes, shapes and the rest

  botijo help COMMAND     All about one of them

Try:
  botijo ada
  botijo ada grace linus --state speaking
  botijo ada --state love --finish plush --color grape
  botijo run -- cargo test
  botijo svg ada --animated > ada.svg
  botijo png ada --size 512 -o ada.png
";

const LOOK: &str = "
Look:
  -s, --state STATE       What it is doing: thinking, working, success...
      --finish FINISH     What it is made of: gloss, glass, plush...
      --shape SHAPE       Its body: circle, cat, ghost...
      --color COLOR       One of ours, such as grape, or any, such as #8b5cf6
      --eyes EYES         Its eyes: pill, dot, big...
      --badge BADGE       A sign in its corner: dot, question, error...
      --speed TIMES       How fast it moves. 1 is the usual
      `botijo list` has all the names. What you leave out comes from NAME.
";

const SCREEN: &str = "
Terminal:
      --blocks KIND       Characters to draw with: half, quadrant, sextant or
                          octant. The best that your terminal is known to draw
      --colors NUMBER     true, 256, 16 or none. As many as your terminal has
      --background COLOR  The colour behind the text, or none if it is unknown.
                          Your terminal is asked for it
      --fps FRAMES        Frames a second, 30 by default. 60 is smoother and
                          sends more to a remote terminal
";

const PIXELS: &str = "\
      --pixels            Real pixels instead of characters. Only for Ghostty and
                          kitty, and it sends from 4 to 20 times more
";

const SHOW: &str = "\
A living bot in the terminal, until you press a key. It looks at the mouse, and
you can press it. Several names give as many bots, next to each other.

Without a terminal to draw on, or with --still, it prints a picture.

Usage: botijo [show] NAME... [OPTIONS]

Options:
      --size COLUMNS      How wide it is, from 4 on. 24 if it fits
      --still             Prints a picture that does not move
      --for SECONDS       Leaves by itself after some time
      --gesture GESTURE   Something to do at the start: hop, spin, wink...
";

const GALLERY: &str = "\
All there is to try, in the whole terminal. Bots look at the mouse, can be
pressed, and go from one state to the next as they do in an app.

Usage: botijo gallery [NAME] [OPTIONS]

Keys:
  up, down                Goes from one list to another
  left, right             Picks something else from the list
  space                   Does the gesture again
  r                       Another look, at random
  n                       Writes another name
  tab                     One bot, all the states, or a crowd
  q, Esc, Ctrl+C          Leaves
";

const RUN: &str = "\
Runs a command with a bot under what it prints. The bot works while the command
does, and is glad or sad at the end. The exit code is the one of the command, so
it can go in front of anything in a script.

What goes to a file or to another program goes there as always, also with
--quiet. Without a terminal it only runs the command.

Usage: botijo run [OPTIONS] [--] COMMAND [ARGUMENTS]...

Options:
  -q, --quiet             Shows what the command prints only if it fails
      --bell              Rings the bell of the terminal at the end
      --name NAME         Which bot works. By default, each command has its own
";

const FILES: &str = "\
A picture of a bot, with a transparent background.

Usage: botijo svg NAME [OPTIONS]
       botijo png NAME [OPTIONS]

Options:
  -o, --output FILE       Where to save it. Without it, or with -, it goes to
                          the standard output
      --size PIXELS       How wide and high it is. 256 by default
      --shadow            With a shadow under it
      --animated          It moves by itself, in a web page or wherever an image
                          can go. Only for SVG
";

const LIST: &str = "\
The names that the other commands take.

Usage: botijo list [KIND]

With a KIND it prints one name on each line, which is handy in scripts:
  states, finishes, shapes, colors, eyes, gestures, badges
";

impl Topic {
    /// The topic of a command.
    pub(crate) fn of(command: &str) -> Option<Self> {
        match command {
            "show" => Some(Self::Show),
            "gallery" => Some(Self::Gallery),
            "run" => Some(Self::Run),
            "svg" | "png" => Some(Self::Files),
            "list" => Some(Self::List),
            _ => None,
        }
    }

    pub(crate) fn text(self) -> String {
        match self {
            Self::All => ALL.to_owned(),
            Self::Show => [SHOW, LOOK, SCREEN, PIXELS].concat(),
            Self::Gallery => [GALLERY, LOOK, SCREEN, PIXELS].concat(),
            Self::Run => [RUN, LOOK, SCREEN].concat(),
            Self::Files => [FILES, LOOK].concat(),
            Self::List => LIST.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_fit_in_eighty_columns() {
        for topic in
            [Topic::All, Topic::Show, Topic::Gallery, Topic::Run, Topic::Files, Topic::List]
        {
            for line in topic.text().lines() {
                assert!(line.chars().count() <= 80, "{line}");
            }
        }
    }
}
