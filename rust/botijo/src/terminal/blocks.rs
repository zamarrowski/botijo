use crate::names::named;

named! {
    /// The characters a picture is made of. Each one splits a cell of the
    /// terminal into dots. The more there are, the finer the picture, but a cell
    /// has only two colours however many it has.
    pub enum Blocks ("kind of blocks") {
        /// Two dots, one over the other, as in `▀`. They are square, each one
        /// has a colour of its own and every font has them.
        Half = "half",
        /// Two across and two down, as in `▚`. They are as old as the halves,
        /// and only the console of Linux lacks them.
        Quadrant = "quadrant",
        /// Two across and three down, as in `🬗`. They are from 2020, and most
        /// terminals draw them by themselves.
        Sextant = "sextant",
        /// Two across and four down, as in `𜴧`. They are square and as fine as
        /// it gets, but they are from 2024 and few fonts have them.
        Octant = "octant",
    }
}

#[expect(clippy::derivable_impls, reason = "`named!` has no room for `#[default]`")]
impl Default for Blocks {
    fn default() -> Self {
        Self::Half
    }
}

const HALVES: [char; 4] = [' ', '▀', '▄', '█'];

const QUADRANTS: [char; 16] =
    [' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█'];

/// The left and the right half, which are not among the sextants.
const HALF_SEXTANTS: [(u32, char); 2] = [(0b01_0101, '▌'), (0b10_1010, '▐')];

/// Octants that had a character before the rest of them came.
const OLD_OCTANTS: [(u8, char); 26] = [
    (0, ' '),
    (1, '\u{1cea8}'),
    (2, '\u{1ceab}'),
    (3, '\u{1fb82}'),
    (5, '▘'),
    (10, '▝'),
    (15, '▀'),
    (20, '\u{1fbe6}'),
    (40, '\u{1fbe7}'),
    (63, '\u{1fb85}'),
    (64, '\u{1cea3}'),
    (80, '▖'),
    (85, '▌'),
    (90, '▞'),
    (95, '▛'),
    (128, '\u{1cea0}'),
    (160, '▗'),
    (165, '▚'),
    (170, '▐'),
    (175, '▜'),
    (192, '▂'),
    (240, '▄'),
    (245, '▙'),
    (250, '▟'),
    (252, '▆'),
    (255, '█'),
];

/// Octants that most terminals leave as an empty box, since their characters are
/// not with the rest, and the closest ones that they do draw.
const RARE_OCTANTS: [(u8, u8); 6] = [(1, 5), (2, 10), (20, 21), (40, 42), (64, 80), (128, 160)];

const FIRST_SEXTANT: u32 = 0x1fb00;
const FIRST_OCTANT: u32 = 0x1cd00;
const FULL: char = '█';

fn sextant(dots: u8) -> char {
    let dots = u32::from(dots & 0b11_1111);

    if let Some((_, half)) = HALF_SEXTANTS.iter().find(|(half, _)| *half == dots) {
        return *half;
    }

    match dots {
        0 => ' ',
        0b11_1111 => FULL,
        _ => {
            let before = HALF_SEXTANTS.iter().filter(|(half, _)| *half < dots).count() as u32;

            char::from_u32(FIRST_SEXTANT + dots - 1 - before).unwrap_or(FULL)
        }
    }
}

fn octant(dots: u8) -> char {
    match OLD_OCTANTS.binary_search_by_key(&dots, |(old, _)| *old) {
        Ok(old) => OLD_OCTANTS[old].1,
        Err(before) => {
            char::from_u32(FIRST_OCTANT + u32::from(dots) - before as u32).unwrap_or(FULL)
        }
    }
}

impl Blocks {
    /// How many dots a cell has, across and down.
    pub const fn dots(self) -> [usize; 2] {
        match self {
            Self::Half => [1, 2],
            Self::Quadrant => [2, 2],
            Self::Sextant => [2, 3],
            Self::Octant => [2, 4],
        }
    }

    /// The dots to fill instead of some that few terminals can show.
    pub(super) fn instead_of(self, dots: u8) -> Option<u8> {
        let rare = RARE_OCTANTS.iter().find(|(rare, _)| self == Self::Octant && *rare == dots);

        rare.map(|(_, common)| *common)
    }

    /// The character with some of its dots filled. Each bit is a dot, from the
    /// lowest one: left to right and then down.
    ///
    /// ```
    /// use botijo::terminal::Blocks;
    ///
    /// assert_eq!(Blocks::Half.symbol(0b01), '▀');
    /// assert_eq!(Blocks::Quadrant.symbol(0b1001), '▚');
    /// ```
    pub fn symbol(self, dots: u8) -> char {
        match self {
            Self::Half => HALVES[usize::from(dots & 0b11)],
            Self::Quadrant => QUADRANTS[usize::from(dots & 0b1111)],
            Self::Sextant => sextant(dots),
            Self::Octant => octant(dots),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn should_have_a_character_of_its_own_for_each_set_of_dots() {
        for blocks in Blocks::ALL {
            let [across, down] = blocks.dots();
            let count = 1_usize << (across * down);
            let symbols: HashSet<char> = (0..count).map(|dots| blocks.symbol(dots as u8)).collect();

            assert_eq!(symbols.len(), count, "{blocks}");
            assert_eq!(blocks.symbol(0), ' ', "{blocks}");
            assert_eq!(blocks.symbol((count - 1) as u8), '█', "{blocks}");
        }
    }

    #[test]
    fn should_follow_the_names_of_unicode() {
        let sextants = [(0b1, '🬀'), (0b11, '🬂'), (0b11_1110, '🬻'), (0b01_0111, '🬕')];
        // BLOCK OCTANT-3, 23, 2345678, 1245678 and 6.
        let octants = [
            (0b100, '\u{1cd00}'),
            (0b110, '\u{1cd01}'),
            (0b1111_1110, '\u{1cde5}'),
            (0b1111_1011, '\u{1cde3}'),
            (0b10_0000, '\u{1cd18}'),
        ];

        for (dots, symbol) in sextants {
            assert_eq!(Blocks::Sextant.symbol(dots), symbol, "{dots:b}");
        }

        for (dots, symbol) in octants {
            assert_eq!(Blocks::Octant.symbol(dots), symbol, "{dots:b}");
        }
    }

    #[test]
    fn should_have_common_characters_instead_of_the_rare_ones() {
        let is_common = |dots: u8| {
            let symbol = u32::from(Blocks::Octant.symbol(dots));

            (0x2580..0x25a0).contains(&symbol) || (0x1cd00..0x1cde6).contains(&symbol)
        };

        for (rare, common) in RARE_OCTANTS {
            assert!(!is_common(rare) && is_common(common) && is_common(!rare), "{rare:b}");
            assert_eq!(Blocks::Octant.instead_of(rare), Some(common));
            assert_eq!(Blocks::Sextant.instead_of(rare), None);
        }
    }

    #[test]
    fn should_use_the_same_old_characters_whatever_the_grid() {
        assert_eq!(Blocks::Sextant.symbol(0b01_0101), '▌');
        assert_eq!(Blocks::Octant.symbol(0b0101_0101), '▌');
        assert_eq!(Blocks::Octant.symbol(0b1111), '▀');
        assert_eq!(Blocks::Octant.symbol(0b1010_0101), '▚');
    }
}
