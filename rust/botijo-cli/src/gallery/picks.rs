use std::{
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

use botijo::{Badge, Color, Eyes, Finish, Gesture, Options, Shape, State};

use crate::words::Kind;

/// What to pick to get what the name of the bot, or its state, says.
const OWN: &str = "by name";

/// Everybody that lives in the gallery.
pub(super) const NAMES: [&str; 72] = [
    "ada",
    "grace",
    "linus",
    "alan",
    "margaret",
    "dennis",
    "barbara",
    "ken",
    "edsger",
    "tim",
    "guido",
    "bjarne",
    "anders",
    "donald",
    "hedy",
    "katherine",
    "radia",
    "frances",
    "john",
    "claude",
    "niklaus",
    "leslie",
    "shafi",
    "vint",
    "brian",
    "rob",
    "james",
    "larry",
    "matz",
    "rasmus",
    "brendan",
    "joan",
    "annie",
    "evelyn",
    "mary",
    "dorothy",
    "karen",
    "sophie",
    "carol",
    "lynn",
    "adele",
    "jean",
    "betty",
    "kay",
    "ruth",
    "kathleen",
    "marlyn",
    "susan",
    "jude",
    "steve",
    "ward",
    "kent",
    "martin",
    "simon",
    "philip",
    "tony",
    "robin",
    "jim",
    "butler",
    "charles",
    "ivan",
    "fernando",
    "judea",
    "silvio",
    "whitfield",
    "ralph",
    "ron",
    "adi",
    "len",
    "manuel",
    "raj",
    "ed",
];

/// Something picked from each list.
#[derive(Clone, Debug)]
pub(super) struct Picks {
    /// What was asked for at the start.
    base: Options,
    pub(super) name: String,
    /// The place of each pick in its list, in the order of [`LISTS`].
    places: [usize; LISTS.len()],
}

/// The lists, from top to bottom.
pub(super) const LISTS: [Kind; 7] = [
    Kind::States,
    Kind::Finishes,
    Kind::Shapes,
    Kind::Colors,
    Kind::Eyes,
    Kind::Badges,
    Kind::Gestures,
];

/// Numbers that nobody can guess, good enough to shuffle bots.
#[derive(Clone, Debug)]
pub(super) struct Dice(u64);

impl Dice {
    pub(super) fn new() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();

        Self(now.subsec_nanos().into())
    }

    /// A number under some other one.
    pub(super) fn roll(&mut self, sides: usize) -> usize {
        // The steps of SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);

        let mut mixed = self.0;

        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);

        (mixed ^ (mixed >> 31)) as usize % sides.max(1)
    }
}

/// Goes some places forward or back among some of them, from one end to the
/// other.
pub(super) fn turned(place: usize, steps: isize, count: usize) -> usize {
    let count = count.max(1).cast_signed();

    (place.cast_signed() + steps).rem_euclid(count).cast_unsigned()
}

/// Whether nothing has to be picked from a list, since the name decides.
fn is_optional(list: Kind) -> bool {
    matches!(list, Kind::Shapes | Kind::Colors | Kind::Eyes | Kind::Badges)
}

/// What a list has.
pub(super) fn words(list: Kind) -> Vec<&'static str> {
    let own = is_optional(list).then_some(OWN);

    own.into_iter().chain(list.words()).collect()
}

/// The name of an option.
fn option_of(list: Kind) -> &'static str {
    match list {
        Kind::States => "state",
        Kind::Finishes => "finish",
        Kind::Shapes => "shape",
        Kind::Colors => "color",
        Kind::Eyes => "eyes",
        Kind::Badges => "badge",
        Kind::Gestures => "gesture",
    }
}

impl Picks {
    pub(super) fn new(base: Options) -> Self {
        let place = |list: Kind, word: &str| {
            words(list).iter().position(|known| *known == word).unwrap_or_default()
        };
        let mut places = [0; LISTS.len()];

        places[0] = place(Kind::States, &base.state.name);
        places[1] = place(Kind::Finishes, base.finish.name());

        Self { name: base.name.clone(), base, places }
    }

    pub(super) fn place(&self, list: usize) -> usize {
        self.places[list]
    }

    pub(super) fn word(&self, list: usize) -> &'static str {
        words(LISTS[list])[self.places[list]]
    }

    /// The word of a list as what it stands for, unless the name decides.
    fn read<T: FromStr>(&self, kind: Kind) -> Option<T> {
        let list = LISTS.iter().position(|list| *list == kind)?;

        self.word(list).parse().ok()
    }

    pub(super) fn pick(&mut self, list: usize, place: usize) {
        self.places[list] = place.min(words(LISTS[list]).len() - 1);
    }

    /// Goes some places forward or back in a list, from one end to the other.
    pub(super) fn turn(&mut self, list: usize, steps: isize) {
        self.places[list] = turned(self.places[list], steps, words(LISTS[list]).len());
    }

    /// Somebody else, made of something else.
    pub(super) fn shuffle(&mut self, dice: &mut Dice) {
        NAMES[dice.roll(NAMES.len())].clone_into(&mut self.name);

        for (place, list) in self.places.iter_mut().zip(LISTS) {
            *place = match list {
                Kind::States | Kind::Finishes => dice.roll(list.words().len()),
                Kind::Gestures => *place,
                _ => 0,
            };
        }
    }

    pub(super) fn gesture(&self) -> Option<Gesture> {
        self.read(Kind::Gestures)
    }

    /// The bot with that name and that state.
    pub(super) fn bot(&self, name: &str, state: State) -> Options {
        let mut bot = self.base.clone().name(name).state(state).interactive(true).follow(true);

        if let Some(finish) = self.read::<Finish>(Kind::Finishes) {
            bot = bot.finish(finish);
        }

        if let Some(shape) = self.read::<Shape>(Kind::Shapes) {
            bot = bot.shape(shape);
        }

        if let Some(color) = self.read::<Color>(Kind::Colors) {
            bot = bot.color(color);
        }

        if let Some(eyes) = self.read::<Eyes>(Kind::Eyes) {
            bot = bot.eyes(eyes);
        }

        if let Some(badge) = self.read::<Badge>(Kind::Badges) {
            bot = bot.badge(badge);
        }

        bot
    }

    /// The state that is picked.
    pub(super) fn state(&self) -> State {
        self.read(Kind::States).unwrap_or(State::Idle)
    }

    /// The bot that is picked.
    pub(super) fn chosen(&self) -> Options {
        self.bot(&self.name, self.state())
    }

    /// What to write to get that bot without the gallery.
    pub(super) fn command(&self) -> String {
        let is_simple =
            |letter: char| letter.is_alphanumeric() || ['-', '_', '.', '@'].contains(&letter);
        let name = if !self.name.is_empty() && self.name.chars().all(is_simple) {
            self.name.clone()
        } else {
            format!("'{}'", self.name.replace('\'', r"'\''"))
        };
        let mut command = format!("botijo {name}");

        for (list, kind) in LISTS.into_iter().enumerate() {
            let is_usual = self.places[list] == 0 || kind == Kind::Gestures;

            if !is_usual {
                command += &[" --", option_of(kind), " ", self.word(list)].concat();
            }
        }

        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ada() -> Picks {
        Picks::new(Options::new("ada").state(State::Thinking).finish(Finish::Plush))
    }

    #[test]
    fn should_start_with_what_was_asked_for() {
        let picks = ada();

        assert_eq!((picks.word(0), picks.word(1), picks.word(2)), ("thinking", "plush", OWN));
        assert_eq!(picks.chosen().state.name, "thinking");
        assert!(picks.chosen().shape.is_none());
    }

    #[test]
    fn should_go_around_a_list() {
        let mut picks = ada();

        picks.pick(0, 0);
        picks.turn(0, -1);
        assert_eq!(picks.word(0), State::ALL[State::ALL.len() - 1].name());
        picks.turn(0, 1);
        assert_eq!(picks.word(0), "idle");
    }

    #[test]
    fn should_write_the_command_of_what_is_picked() {
        let mut picks = ada();

        assert_eq!(picks.command(), "botijo ada --state thinking --finish plush");

        "it's me".clone_into(&mut picks.name);
        picks.pick(0, 0);
        picks.pick(1, 0);
        picks.pick(3, 2);

        assert_eq!(picks.command(), r"botijo 'it'\''s me' --color honey");
    }

    #[test]
    fn should_shuffle_within_the_lists() {
        let mut dice = Dice(7);
        let mut picks = ada();

        for _ in 0..200 {
            picks.shuffle(&mut dice);
            assert!(NAMES.contains(&picks.name.as_str()));
            assert!(!picks.command().is_empty());
        }
    }
}
