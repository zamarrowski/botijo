use std::{
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

use botijo::{Badge, Color, Eyes, Finish, Gesture, Options, Rgb, Shape, Silhouette, State};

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
    /// What was asked for and no list has.
    base: Options,
    pub(super) name: String,
    /// What each list has, in the order of [`LISTS`].
    words: [Vec<String>; LISTS.len()],
    /// The place of each pick in its list.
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
fn words_of(list: Kind) -> Vec<String> {
    let own = is_optional(list).then_some(OWN);

    own.into_iter().chain(list.words()).map(str::to_owned).collect()
}

/// A colour as somebody would write it.
fn name_of(color: Rgb) -> String {
    let known = Color::ALL.iter().find(|known| Rgb::from(**known) == color);

    known.map_or_else(|| color.to_string(), |known| known.name().to_owned())
}

/// A word as a shell takes it.
fn quoted(word: &str) -> String {
    let is_simple =
        |letter: char| letter.is_alphanumeric() || ['-', '_', '.', '@'].contains(&letter);

    if !word.is_empty() && word.chars().all(is_simple) {
        return word.to_owned();
    }

    format!("'{}'", word.replace('\'', r"'\''"))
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
    pub(super) fn new(mut base: Options) -> Self {
        let mut words = LISTS.map(words_of);
        let mut places = [0; LISTS.len()];
        // From now on, the lists say it.
        let shape = match base.shape.take() {
            Some(Silhouette::Shape(shape)) => Some(shape.name().to_owned()),
            _ => None,
        };
        let color = base.color.take().map(|[light, _]| name_of(light));
        let eyes = base.eyes.take().map(|eyes| eyes.name().to_owned());
        let badge = base.badge.take().map(|badge| badge.name().to_owned());
        let [state, finish] = [&*base.state.name, base.finish.name()].map(str::to_owned);
        let asked = [Some(state), Some(finish), shape, color, eyes, badge, None];

        for ((words, place), word) in words.iter_mut().zip(&mut places).zip(asked) {
            let Some(word) = word else { continue };

            *place = words.iter().position(|known| *known == word).unwrap_or_else(|| {
                // A colour that is none of ours.
                words.push(word);
                words.len() - 1
            });
        }

        Self { name: base.name.clone(), base, words, places }
    }

    /// What there is in a list.
    pub(super) fn words(&self, list: usize) -> &[String] {
        &self.words[list]
    }

    pub(super) fn place(&self, list: usize) -> usize {
        self.places[list]
    }

    pub(super) fn word(&self, list: usize) -> &str {
        &self.words[list][self.places[list]]
    }

    /// The word of a list as what it stands for, unless the name decides.
    fn read<T: FromStr>(&self, kind: Kind) -> Option<T> {
        let list = LISTS.iter().position(|list| *list == kind)?;

        self.word(list).parse().ok()
    }

    pub(super) fn pick(&mut self, list: usize, place: usize) {
        self.places[list] = place.min(self.words[list].len() - 1);
    }

    /// Goes some places forward or back in a list, from one end to the other.
    pub(super) fn turn(&mut self, list: usize, steps: isize) {
        self.places[list] = turned(self.places[list], steps, self.words[list].len());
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

        if let Some(color) = self.read::<Rgb>(Kind::Colors) {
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
        let mut command = format!("botijo {}", quoted(&self.name));

        for (list, kind) in LISTS.into_iter().enumerate() {
            let is_usual = self.places[list] == 0 || kind == Kind::Gestures;

            if !is_usual {
                command += &[" --", option_of(kind), " ", &quoted(self.word(list))].concat();
            }
        }

        if self.base.speed != Options::default().speed {
            command += &[" --speed ", &self.base.speed.to_string()].concat();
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
    fn should_remember_all_that_was_asked_for() {
        let asked = Options::new("ada")
            .shape(Shape::Cat)
            .color(Color::Grape)
            .eyes(Eyes::Big)
            .badge(Badge::Question)
            .speed(2.0);
        let mut picks = Picks::new(asked.clone());
        let command = "botijo ada --shape cat --color grape --eyes big --badge question --speed 2";

        assert_eq!(picks.command(), command);
        assert_eq!(picks.chosen(), asked.interactive(true).follow(true));

        // What the name says, and not what was asked for.
        for list in 2..6 {
            picks.pick(list, 0);
        }

        assert_eq!(picks.command(), "botijo ada --speed 2");
        assert_eq!((picks.chosen().shape, picks.chosen().color), (None, None));
    }

    #[test]
    fn should_keep_a_colour_that_is_none_of_ours() {
        let mut picks = Picks::new(Options::new("ada").color(Rgb(1, 2, 255)));

        assert_eq!(picks.command(), "botijo ada --color '#0102ff'");
        assert_eq!(picks.chosen().color, Some([Rgb(1, 2, 255); 2]));

        // It is the last one of the list, and the first one comes after it.
        picks.turn(3, 1);
        assert_eq!(picks.word(3), OWN);
        picks.turn(3, -1);
        assert_eq!(picks.word(3), "#0102ff");
    }

    #[test]
    fn should_shuffle_within_the_lists() {
        let mut dice = Dice(7);
        let mut picks = ada();

        for _ in 0..200 {
            picks.shuffle(&mut dice);
            assert!(NAMES.contains(&picks.name.as_str()));
            assert_ne!(picks.command(), "");
        }
    }
}
