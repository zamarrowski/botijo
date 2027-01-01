use std::{ops::RangeInclusive, sync::LazyLock};

use crate::{
    core::color::{Oklch, Rgb, to_oklch, turn_between},
    names::named,
};

named! {
    /// How many colours a terminal can show.
    pub enum Colors ("number of colors") {
        /// All of them, in 24 bits. Nearly every terminal of today can.
        True = "true",
        /// The 256 of xterm.
        Ansi256 = "256",
        /// The 16 that each theme picks for itself, so they are only roughly
        /// those of the bot.
        Ansi16 = "16",
        /// Only that of the text. Bots are drawn with holes for eyes.
        None = "none",
    }
}

#[expect(clippy::derivable_impls, reason = "`named!` has no room for `#[default]`")]
impl Default for Colors {
    fn default() -> Self {
        Self::True
    }
}

/// A colour the way a terminal takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellColor {
    /// Any colour.
    Rgb(Rgb),
    /// One of the 256 of xterm. The first 16 are those of the theme.
    Indexed(u8),
}

impl CellColor {
    /// What it looks like, unless that depends on the theme of the terminal.
    pub fn rgb(self) -> Option<Rgb> {
        match self {
            Self::Rgb(color) => Some(color),
            Self::Indexed(0..16) => None,
            Self::Indexed(index) => Some(palette(index)),
        }
    }
}

/// What most terminals show for the first 16 colours.
const BASIC: [u32; 16] = [
    0x00_0000, 0xcd_0000, 0x00_cd00, 0xcd_cd00, 0x00_00ee, 0xcd_00cd, 0x00_cdcd, 0xe5_e5e5,
    0x7f_7f7f, 0xff_0000, 0x00_ff00, 0xff_ff00, 0x5c_5cff, 0xff_00ff, 0x00_ffff, 0xff_ffff,
];

/// Brightness of each step of the cube of 6 × 6 × 6 colours.
const STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// Colours with less chroma than this are greys to the eye.
const GREY: f64 = 0.045;

/// The colour of xterm with an index.
fn palette(index: u8) -> Rgb {
    match index {
        0..16 => Rgb::hex(BASIC[usize::from(index)]),
        16..232 => {
            let at = usize::from(index - 16);

            Rgb(STEPS[at / 36], STEPS[at / 6 % 6], STEPS[at % 6])
        }
        232.. => [8 + (index - 232) * 10; 3].into(),
    }
}

/// All of them, by lightness, chroma and hue.
static SEEN: LazyLock<Vec<Oklch>> =
    LazyLock::new(|| (0..=255).map(|index| to_oklch(palette(index))).collect());

/// How much more another hue shows than another lightness. On a smooth body it
/// looks like a stain.
const STAIN: f64 = 3.0;

/// How different two colours look.
fn distance(one: Oklch, other: Oklch) -> f64 {
    let turn = turn_between(one[2], other[2]);
    let hue = 2.0 * one[1] * other[1] * (1.0 - turn.cos());

    (one[0] - other[0]).powi(2) + (one[1] - other[1]).powi(2) + hue * STAIN
}

/// The closest of some colours of xterm.
fn closest(color: Oklch, among: impl Iterator<Item = u8>) -> Option<u8> {
    among
        .map(|index| (index, distance(color, SEEN[usize::from(index)])))
        .min_by(|(_, one), (_, other)| one.total_cmp(other))
        .map(|(index, _)| index)
}

impl Colors {
    /// The closest colour that the terminal can show. There is none without
    /// colours.
    ///
    /// ```
    /// use botijo::{Rgb, terminal::{CellColor, Colors}};
    ///
    /// let orange = Rgb(255, 135, 0);
    ///
    /// assert_eq!(Colors::True.closest(orange), Some(CellColor::Rgb(orange)));
    /// assert_eq!(Colors::Ansi256.closest(orange), Some(CellColor::Indexed(208)));
    /// assert_eq!(Colors::None.closest(orange), None);
    /// ```
    pub fn closest(self, color: Rgb) -> Option<CellColor> {
        match self {
            Self::True => Some(CellColor::Rgb(color)),
            // The first 16 are whatever the theme says, so they are not safe.
            Self::Ansi256 => closest(to_oklch(color), 16..=255).map(CellColor::Indexed),
            Self::Ansi16 => closest(to_oklch(color), 0..=15).map(CellColor::Indexed),
            Self::None => None,
        }
    }
}

/// The colours of a bot in a terminal that only has 16: a single hue, once dark
/// and once bright. If each dot chose its own, the bot would be a patchwork.
#[derive(Clone, Copy, Debug)]
pub(super) struct Duotone {
    base: Oklch,
}

/// A colour with this lightness or less, and not too vivid, is black.
const INK: Oklch = [0.35, 0.09, 0.0];
/// A hue that is further than this from that of the body is not its light nor
/// its shade, but something else, such as a badge.
const FAR: f64 = 1.0;
/// Red, yellow, green, cyan, blue and magenta. The bright ones come 8 later.
const HUES: RangeInclusive<u8> = 1..=6;

impl Duotone {
    pub(super) fn of(base: Rgb) -> Self {
        Self { base: to_oklch(base) }
    }

    pub(super) fn closest(&self, color: Rgb) -> CellColor {
        let color @ [lightness, chroma, hue] = to_oklch(color);

        if chroma < GREY || (lightness < INK[0] && chroma < INK[1]) {
            return CellColor::Indexed(closest(color, [0, 7, 8, 15].into_iter()).unwrap_or(7));
        }

        let is_own = self.base[1] >= GREY && turn_between(self.base[2], hue).abs() < FAR;
        let wanted = if is_own { self.base[2] } else { hue };
        let turn = |index: &u8| turn_between(SEEN[usize::from(*index)][2], wanted).abs();
        let dark = HUES.min_by(|one, other| turn(one).total_cmp(&turn(other))).unwrap_or(7);

        CellColor::Indexed(if lightness > self.base[0] { dark + 8 } else { dark })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::color::mix;

    fn index_of(colors: Colors, color: Rgb) -> Option<u8> {
        match colors.closest(color) {
            Some(CellColor::Indexed(index)) => Some(index),
            _ => None,
        }
    }

    #[test]
    fn should_find_each_colour_of_xterm_in_its_place() {
        for index in 16..=255 {
            let found = index_of(Colors::Ansi256, palette(index)).map(palette);

            assert_eq!(found, Some(palette(index)), "{index}");
        }
    }

    #[test]
    fn should_not_stain_a_body_with_other_hues() {
        // Light, middle and shade of some glossy bodies.
        for [light, middle, shade] in [
            [0xff_b27a, 0xff_7f32, 0xe0_4a10],
            [0xa9_8bff, 0x7c_4dff, 0x4b_1fc4],
            [0x6a_a0ff, 0x3b_6cff, 0x4a_30d8],
        ] {
            let [light, middle, shade] = [light, middle, shade].map(Rgb::hex);
            let steps = (0..=40).map(|step| f64::from(step) / 20.0);
            let wanted = steps.map(|step| match step {
                ..1.0 => mix(light, middle, step),
                _ => mix(middle, shade, step - 1.0),
            });

            for color in wanted {
                let found = index_of(Colors::Ansi256, color).map_or(Rgb::WHITE, palette);
                let turn = turn_between(to_oklch(color)[2], to_oklch(found)[2]);

                assert!(turn.abs() < 0.2, "{color} turns into {found}");
            }
        }
    }

    #[test]
    fn should_keep_a_body_in_one_hue_when_there_are_only_16_colours() {
        let bodies = [
            ([0xff_b27a, 0xff_7f32, 0xe0_4a10], 1),
            ([0x9a_f7cf, 0x6f_e3bd, 0x1f_b8a0], 6),
            ([0x6a_a0ff, 0x3b_6cff, 0x4a_30d8], 4),
        ];

        for ([light, base, shade], dark) in bodies {
            let colors = Duotone::of(Rgb::hex(base));

            assert_eq!(colors.closest(Rgb::hex(light)), CellColor::Indexed(dark + 8), "{light:x}");
            assert_eq!(colors.closest(Rgb::hex(shade)), CellColor::Indexed(dark), "{shade:x}");
        }
    }

    #[test]
    fn should_keep_eyes_and_badges_apart_from_the_body() {
        let colors = Duotone::of(Rgb::hex(0x3b_6cff));

        assert_eq!(colors.closest(Rgb::hex(0x0b_1226)), CellColor::Indexed(0));
        assert_eq!(colors.closest(Rgb::hex(0xff_fdf8)), CellColor::Indexed(15));
        assert_eq!(colors.closest(Rgb::hex(0xe0_3131)), CellColor::Indexed(9));
    }

    #[test]
    fn should_have_no_colour_to_offer_without_colours() {
        assert_eq!(Colors::None.closest(Rgb::WHITE), None);
    }
}
