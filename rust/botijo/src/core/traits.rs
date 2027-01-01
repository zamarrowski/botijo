use unicode_normalization::{UnicodeNormalization, is_nfc};

use super::{
    colors::Color,
    geometry::lerp,
    hash::{pick, unit},
    shapes::Shape,
};
use crate::names::named;

named! {
    /// Every pair of eyes.
    pub enum Eyes ("eyes") {
        /// Taller than wide, with round ends.
        Pill = "pill",
        /// Almost round.
        Oval = "oval",
        /// Small and round.
        Dot = "dot",
        /// Thin and long.
        Tall = "tall",
        /// With corners.
        Block = "block",
        /// Large and round.
        Big = "big",
    }
}

/// What a name turns into.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Traits {
    /// Its body.
    pub shape: Shape,
    /// Its colour.
    pub color: Color,
    /// Its eyes.
    pub eyes: Eyes,
    /// Gap between the eyes. `1` is the average bot.
    pub gap: f64,
    /// Side it likes to look at, from `-1` to `1`.
    pub side: f64,
    /// From `0` to `1`. Keeps bots from moving in unison.
    pub phase: f64,
}

// How often each value comes out of a name. A new value starts at `0`: it can
// be asked for, but nobody's bot changes until the next major version.
macro_rules! weights {
    ($type:ident { $($variant:ident: $weight:literal),* $(,)? }) => {
        &[$(($type::$variant, $type::$variant.name(), $weight)),*]
    };
}

const SHAPES: &[(Shape, &str, f64)] = weights!(Shape {
    Circle: 3.0,
    Squircle: 3.0,
    Pebble: 3.0,
    Pill: 2.0,
    Egg: 2.0,
    Drop: 2.0,
    Triangle: 2.0,
    Diamond: 2.0,
    Hexagon: 2.0,
    Star: 2.0,
    Flower: 2.0,
    Clover: 2.0,
    Heart: 1.0,
    Cloud: 2.0,
    Ghost: 2.0,
    Cat: 1.5,
    Bear: 1.5,
    Bunny: 1.5,
});

const COLORS: &[(Color, &str, f64)] = weights!(Color {
    Tangerine: 3.0,
    Honey: 3.0,
    Lime: 2.0,
    Leaf: 2.0,
    Mint: 3.0,
    Teal: 2.0,
    Sky: 3.0,
    Cobalt: 3.0,
    Grape: 3.0,
    Lilac: 3.0,
    Bubblegum: 3.0,
    Rose: 2.0,
    Cherry: 2.0,
    Peach: 3.0,
    Milk: 1.0,
    Ink: 1.0,
});

const EYES: &[(Eyes, &str, f64)] =
    weights!(Eyes { Pill: 5.0, Oval: 3.0, Dot: 2.0, Tall: 2.0, Block: 2.0, Big: 1.5 });

/// The look a name gives. Same name, same bot, on every machine, on the web
/// and in every version of the same major.
///
/// ```
/// use botijo::{Color, Eyes, Shape, traits_of};
///
/// let ada = traits_of("ada");
///
/// assert_eq!((ada.shape, ada.color, ada.eyes), (Shape::Circle, Color::Mint, Eyes::Block));
/// ```
pub fn traits_of(name: &str) -> Traits {
    let composed: String;
    let seed = if is_nfc(name) {
        name
    } else {
        composed = name.nfc().collect();
        &composed
    };

    Traits {
        shape: pick(seed, "shape", SHAPES),
        color: pick(seed, "color", COLORS),
        eyes: pick(seed, "eyes", EYES),
        gap: lerp(0.88, 1.16, unit(seed, "gap")),
        side: lerp(-1.0, 1.0, unit(seed, "side")),
        phase: unit(seed, "phase"),
    }
}
