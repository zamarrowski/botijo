use std::io;

use crate::{print, words::Kind};

/// Where names start, after the one of their list.
const INDENT: usize = 10;
const WIDTH: usize = 80;

/// The names of a list after its title, in as many lines as they take.
fn paragraph(kind: Kind) -> String {
    let mut lines = vec![format!("{:INDENT$}", kind.name())];

    for word in kind.words() {
        if lines.last().is_some_and(|line| line.len() + word.len() > WIDTH) {
            lines.push(" ".repeat(INDENT));
        }

        if let Some(line) = lines.last_mut() {
            *line += word;
            line.push(' ');
        }
    }

    lines.iter().map(|line| line.trim_end().to_owned() + "\n").collect()
}

/// Prints the names of a list, one on each line, or those of all of them.
pub(crate) fn list(kind: Option<Kind>) -> io::Result<()> {
    print(&match kind {
        Some(kind) => kind.words().join("\n") + "\n",
        None => Kind::ALL.map(paragraph).concat(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_keep_every_list_within_the_screen() {
        for kind in Kind::ALL {
            let text = paragraph(kind);
            let words: Vec<&str> = text.split_whitespace().skip(1).collect();

            assert!(text.lines().all(|line| line.len() <= WIDTH), "{text}");
            assert_eq!(words, kind.words());
        }
    }
}
