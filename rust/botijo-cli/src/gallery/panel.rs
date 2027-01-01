use botijo::{
    Color, Rgb,
    terminal::{CellColor, Profile},
};
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color as Ink, Modifier, Style},
    text::{Line, Span},
    widgets::Widget,
};

use super::picks::{LISTS, Picks, turned, words};
use crate::words::Kind;

/// How many columns the titles of the lists take.
const TITLES: u16 = 9;
/// Columns of a sample of a colour.
const SAMPLE: u16 = 2;

/// The lists of everything there is to pick, one under the other.
#[derive(Debug, Default)]
pub(super) struct Panel {
    /// The list that the keys go through.
    focus: usize,
    /// Where each list is.
    lists: [Rect; LISTS.len()],
    /// Where each word is, with its list and its place in it.
    words: Vec<(Rect, usize, usize)>,
}

/// Something that can be picked, and how wide it is.
struct Chip {
    line: Line<'static>,
    width: u16,
}

/// A list with the place of each of its words.
struct Block {
    chips: Vec<Chip>,
    places: Vec<Position>,
    height: u16,
}

impl Block {
    fn new(chips: Vec<Chip>, width: u16) -> Self {
        let places = flow(chips.iter().map(|chip| chip.width), width);
        let height = places.last().map_or(0, |last| last.y + 1);

        Self { chips, places, height }
    }
}

/// How many lines there are between one list and the next. There are none if
/// they do not fit with them.
fn gap_in(blocks: &[Block], height: u16) -> u16 {
    let lines: u16 = blocks.iter().map(|block| block.height).sum();

    u16::from(height >= lines + blocks.len() as u16 - 1)
}

/// Places things of some widths one after the other, in as many lines as they
/// take.
fn flow(widths: impl Iterator<Item = u16>, width: u16) -> Vec<Position> {
    let mut place = Position::ORIGIN;

    widths
        .map(|length| {
            if place.x > 0 && place.x + length > width {
                place = Position::new(0, place.y + 1);
            }

            let here = place;

            place.x += length;
            here
        })
        .collect()
}

pub(super) fn ink_of(color: Rgb, profile: &Profile) -> Option<Ink> {
    profile.colors.closest(color).map(|color| match color {
        CellColor::Rgb(Rgb(red, green, blue)) => Ink::Rgb(red, green, blue),
        CellColor::Indexed(index) => Ink::Indexed(index),
    })
}

/// A word of a list, or a sample of a colour, which is taller if it is picked.
fn chip_of(
    list: Kind,
    word: &'static str,
    style: Style,
    is_picked: bool,
    profile: &Profile,
) -> Chip {
    let color = word.parse::<Color>().ok().filter(|_| list == Kind::Colors);

    if let Some(color) = color.and_then(|color| ink_of(color.into(), profile)) {
        let sample = if is_picked { "██" } else { "▄▄" };

        return Chip { line: Line::styled(sample, Style::new().fg(color)), width: SAMPLE };
    }

    let style = if is_picked { style } else { Style::new() };

    Chip { line: Line::styled(format!(" {word} "), style), width: word.len() as u16 + 2 }
}

impl Panel {
    pub(super) fn list(&self) -> usize {
        self.focus
    }

    pub(super) fn focus(&mut self, list: usize) {
        self.focus = list;
    }

    /// Goes some lists down, from one end to the other.
    pub(super) fn go(&mut self, steps: isize) {
        self.focus = turned(self.focus, steps, LISTS.len());
    }

    /// The list and the place in it of what is somewhere on the screen.
    pub(super) fn at(&self, place: Position) -> Option<(usize, usize)> {
        let found = self.words.iter().find(|(area, ..)| area.contains(place));

        found.map(|(_, list, at)| (*list, *at))
    }

    pub(super) fn list_at(&self, place: Position) -> Option<usize> {
        self.lists.iter().position(|area| area.contains(place))
    }

    pub(super) fn draw(
        &mut self,
        area: Rect,
        buffer: &mut Buffer,
        picks: &Picks,
        profile: &Profile,
        accent: Style,
    ) {
        let width = area.width.saturating_sub(TITLES).max(1);
        let blocks = LISTS.iter().enumerate().map(|(list, kind)| {
            let chips = words(*kind)
                .into_iter()
                .enumerate()
                .map(|(at, word)| chip_of(*kind, word, accent, picks.place(list) == at, profile));

            Block::new(chips.collect(), width)
        });
        let blocks: Vec<Block> = blocks.collect();
        let mut top = i32::from(area.y) + self.start(&blocks, area.height);
        let gap = gap_in(&blocks, area.height);

        self.words.clear();

        for (list, block) in blocks.into_iter().enumerate() {
            let height = block.height;

            self.draw_block(list, block, area, top, buffer);
            top += i32::from(height + gap);
        }
    }

    /// Where the first list goes, which may be out of sight: the one in use is
    /// always on the screen, however small it is.
    fn start(&self, blocks: &[Block], height: u16) -> i32 {
        let gap = gap_in(blocks, height);
        let length = |blocks: &[Block]| {
            let lines: u16 = blocks.iter().map(|block| block.height + gap).sum();

            lines.saturating_sub(gap)
        };
        let hidden = length(&blocks[..=self.focus]).saturating_sub(height);

        i32::from(height.saturating_sub(length(blocks)) / 2) - i32::from(hidden)
    }

    fn draw_block(&mut self, list: usize, block: Block, area: Rect, top: i32, buffer: &mut Buffer) {
        // What is left of a line once it is cut at the edges of the area.
        let on_screen = |x: u16, y: i32, width: u16| {
            let line = Rect::new(x, u16::try_from(y).ok()?, width, 1);

            (line.y >= area.y).then(|| line.intersection(area)).filter(|line| !line.is_empty())
        };
        let y = u16::try_from(top.max(0)).unwrap_or_default();

        self.lists[list] = Rect::new(area.x, y, area.width, block.height).intersection(area);

        if let Some(line) = on_screen(area.x, top, TITLES) {
            self.title(list).render(line, buffer);
        }

        for (at, (chip, place)) in block.chips.into_iter().zip(block.places).enumerate() {
            let left = area.x + TITLES + place.x;
            let Some(line) = on_screen(left, top + i32::from(place.y), chip.width) else {
                continue;
            };

            chip.line.render(line, buffer);
            self.words.push((line, list, at));
        }
    }

    /// The name of a list, which stands out if it is the one in use.
    fn title(&self, list: usize) -> Line<'static> {
        let name = LISTS[list].name();
        let name = match LISTS[list] {
            Kind::Eyes => name,
            Kind::Finishes => "finish",
            _ => name.trim_end_matches('s'),
        };
        let [mark, style] = if list == self.focus {
            [("›", Modifier::BOLD), (name, Modifier::BOLD)]
        } else {
            [(" ", Modifier::DIM), (name, Modifier::DIM)]
        }
        .map(|(text, modifier)| Span::styled(text, Style::new().add_modifier(modifier)));

        Line::from(vec![mark, style])
    }
}

#[cfg(test)]
mod tests {
    use botijo::Options;

    use super::*;

    #[test]
    fn should_break_the_lines_where_words_do_not_fit() {
        let places = flow([4, 4, 4, 20, 2].into_iter(), 10);
        let expected = [(0, 0), (4, 0), (0, 1), (0, 2), (0, 3)].map(Position::from);

        assert_eq!(places, expected);
    }

    #[test]
    fn should_find_what_is_drawn_somewhere() {
        let mut panel = Panel::default();
        let area = Rect::new(30, 1, 50, 21);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
        let picks = Picks::new(Options::new("ada"));
        let profile = Profile::default();

        panel.draw(area, &mut buffer, &picks, &profile, Style::new());

        for (list, kind) in LISTS.into_iter().enumerate() {
            let seen = panel.words.iter().filter(|(_, of, _)| *of == list).count();

            assert_eq!(seen, words(kind).len(), "{} are out of sight", kind.name());
        }

        let (place, list, at) = panel.words[30];

        assert_eq!(panel.at(place.as_position()), Some((list, at)));
        assert_eq!(panel.list_at(place.as_position()), Some(list));
        assert_eq!(panel.at(Position::new(0, 0)), None);
    }

    #[test]
    fn should_keep_the_list_in_use_in_sight() {
        let mut panel = Panel::default();
        let area = Rect::new(0, 0, 40, 6);
        let mut buffer = Buffer::empty(area);
        let picks = Picks::new(Options::new("ada"));

        for list in 0..LISTS.len() {
            panel.focus(list);
            panel.draw(area, &mut buffer, &picks, &Profile::default(), Style::new());
            assert!(panel.words.iter().any(|(_, of, _)| *of == list), "{list}");
        }
    }
}
