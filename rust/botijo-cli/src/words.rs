use std::fmt::Display;

use botijo::{Badge, Color, Eyes, Finish, Gesture, Shape, State};

/// Words for things that have another name here.
const SYNONYMS: [(&str, &str); 26] = [
    ("blue", "cobalt"),
    ("red", "cherry"),
    ("green", "leaf"),
    ("purple", "grape"),
    ("violet", "grape"),
    ("pink", "bubblegum"),
    ("black", "ink"),
    ("white", "milk"),
    ("yellow", "honey"),
    ("orange", "tangerine"),
    ("turquoise", "teal"),
    ("cyan", "sky"),
    ("done", "success"),
    ("ok", "success"),
    ("fail", "error"),
    ("failed", "error"),
    ("busy", "working"),
    ("running", "working"),
    ("talking", "speaking"),
    ("asleep", "sleeping"),
    ("jump", "hop"),
    ("round", "circle"),
    ("square", "squircle"),
    ("shiny", "gloss"),
    ("wool", "crochet"),
    ("fur", "plush"),
];

/// A list of things with a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    States,
    Finishes,
    Shapes,
    Colors,
    Eyes,
    Gestures,
    Badges,
}

impl Kind {
    pub(crate) const ALL: [Self; 7] = [
        Self::States,
        Self::Finishes,
        Self::Shapes,
        Self::Colors,
        Self::Eyes,
        Self::Gestures,
        Self::Badges,
    ];

    /// What it is called, for many of them.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::States => "states",
            Self::Finishes => "finishes",
            Self::Shapes => "shapes",
            Self::Colors => "colors",
            Self::Eyes => "eyes",
            Self::Gestures => "gestures",
            Self::Badges => "badges",
        }
    }

    /// Reads a name, for one or for many.
    pub(crate) fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| {
            let many = kind.name();

            word == many
                || many.strip_suffix('s').is_some_and(|one| word == one)
                || many.strip_suffix("es").is_some_and(|one| word == one)
        })
    }

    /// The names of all there are.
    pub(crate) fn words(self) -> Vec<&'static str> {
        fn names<T: Copy>(all: &[T], name: fn(T) -> &'static str) -> Vec<&'static str> {
            all.iter().map(|value| name(*value)).collect()
        }

        match self {
            Self::States => names(State::ALL, State::name),
            Self::Finishes => names(Finish::ALL, Finish::name),
            Self::Shapes => names(Shape::ALL, Shape::name),
            Self::Colors => names(Color::ALL, Color::name),
            Self::Eyes => names(Eyes::ALL, Eyes::name),
            Self::Gestures => names(Gesture::ALL, Gesture::name),
            Self::Badges => names(Badge::ALL, Badge::name),
        }
    }
}

/// How many letters have to change to turn a word into another one. Two that
/// are next to each other and swap places count as one.
fn distance(one: &str, other: &str) -> usize {
    let [one, other] = [one, other].map(|word| word.chars().collect::<Vec<_>>());
    let mut rows = vec![(0..=other.len()).collect::<Vec<_>>()];

    for (y, letter) in one.iter().enumerate() {
        let mut row = vec![y + 1];

        for (x, goal) in other.iter().enumerate() {
            let change = rows[y][x] + usize::from(letter != goal);
            let mut least = change.min(rows[y][x + 1] + 1).min(row[x] + 1);

            if x > 0 && y > 0 && *letter == other[x - 1] && one[y - 1] == *goal {
                least = least.min(rows[y - 1][x - 1] + 1);
            }

            row.push(least);
        }

        rows.push(row);
    }

    rows[one.len()][other.len()]
}

/// The word that somebody most likely meant.
pub(crate) fn closest<'a>(word: &str, among: &[&'a str]) -> Option<&'a str> {
    let word = word.to_lowercase();
    let synonym = SYNONYMS.iter().find(|(other, _)| *other == word).map(|(_, known)| *known);

    if let Some(known) = among.iter().find(|known| Some(**known) == synonym) {
        return Some(known);
    }

    among
        .iter()
        .map(|known| {
            let is_start = word.len() > 1 && known.starts_with(&word);

            (if is_start { 1 } else { distance(&word, known) }, *known)
        })
        .filter(|(changes, known)| *changes <= (known.len().min(word.len()) / 3).max(1))
        .min_by_key(|(changes, _)| *changes)
        .map(|(_, known)| known)
}

/// Explains that a word is not one of those it could be.
pub(crate) fn explain(problem: impl Display, word: &str, among: &[&str]) -> String {
    match closest(word, among) {
        Some(known) => format!("{problem}. Did you mean {known}?"),
        None => format!("{problem}. There are: {}.", among.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_count_what_changes_between_two_words() {
        assert_eq!(distance("idle", "idle"), 0);
        assert_eq!(distance("idel", "idle"), 1);
        assert_eq!(distance("thinkin", "thinking"), 1);
        assert_eq!(distance("", "hop"), 3);
        assert_eq!(distance("plush", "pearl"), 4);
    }

    #[test]
    fn should_guess_what_was_meant() {
        let states = Kind::States.words();
        let colors = Kind::Colors.words();

        assert_eq!(closest("thinkng", &states), Some("thinking"));
        assert_eq!(closest("Slepeing", &states), Some("sleeping"));
        assert_eq!(closest("think", &states), Some("thinking"));
        assert_eq!(closest("done", &states), Some("success"));
        assert_eq!(closest("blue", &colors), Some("cobalt"));
        assert_eq!(closest("xyz", &states), None);
        assert_eq!(closest("", &states), None);
    }

    #[test]
    fn should_only_use_synonyms_that_are_there() {
        assert_eq!(closest("blue", &Kind::States.words()), None);
    }

    #[test]
    fn should_give_the_whole_list_when_there_is_no_guess() {
        let text = explain("there are no such eyes", "zzz", &["pill", "oval"]);

        assert_eq!(text, "there are no such eyes. There are: pill, oval.");
    }

    #[test]
    fn should_take_kinds_in_singular_and_in_plural() {
        assert_eq!(Kind::named("states"), Some(Kind::States));
        assert_eq!(Kind::named("finish"), Some(Kind::Finishes));
        assert_eq!(Kind::named("color"), Some(Kind::Colors));
        assert_eq!(Kind::named("eye"), Some(Kind::Eyes));
        assert_eq!(Kind::named("s"), None);

        for kind in Kind::ALL {
            assert!(!kind.words().is_empty(), "{}", kind.name());
        }
    }
}
