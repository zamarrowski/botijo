use std::{fmt, str::FromStr};

use super::{
    colors::Color,
    geometry::{TAU, lerp, whole},
};
use crate::names::UnknownName;

/// A colour, from its red, green and blue. Written and read as `#ff7f32`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rgb(
    /// Red, from 0 to 255.
    pub u8,
    /// Green, from 0 to 255.
    pub u8,
    /// Blue, from 0 to 255.
    pub u8,
);

impl Rgb {
    /// White.
    pub const WHITE: Self = Self(255, 255, 255);
    /// Black.
    pub const BLACK: Self = Self(0, 0, 0);

    /// Reads a colour from a number such as `0xff7f32`.
    pub const fn hex(value: u32) -> Self {
        let [_, red, green, blue] = value.to_be_bytes();

        Self(red, green, blue)
    }

    pub(crate) fn channels(self) -> [f64; 3] {
        [self.0, self.1, self.2].map(f64::from)
    }

    fn from_channels(channels: [f64; 3]) -> Self {
        let [red, green, blue] = channels.map(|value| whole(value) as u8);

        Self(red, green, blue)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

impl From<Color> for Rgb {
    fn from(color: Color) -> Self {
        color.rgb()
    }
}

impl From<[u8; 3]> for Rgb {
    fn from([red, green, blue]: [u8; 3]) -> Self {
        Self(red, green, blue)
    }
}

impl FromStr for Rgb {
    type Err = UnknownName;

    /// Reads the name of a [`Color`] or a hex value of three or six digits.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let unknown = || UnknownName { kind: "color", name: text.to_owned() };
        let Some(digits) = text.strip_prefix('#') else {
            return text.parse::<Color>().map(Self::from);
        };
        let wide = match digits.len() {
            3 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
            _ => digits.to_owned(),
        };

        if wide.len() != 6 || !wide.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return Err(unknown());
        }

        u32::from_str_radix(&wide, 16).map(Self::hex).map_err(|_| unknown())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Rgb {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;

        text.parse().map_err(serde::de::Error::custom)
    }
}

/// Lightness, chroma and hue. The hue is in radians.
pub(crate) type Oklch = [f64; 3];

/// Shortest way from one angle to another.
pub(crate) fn turn_between(from: f64, to: f64) -> f64 {
    (to - from + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0
}

fn to_linear(value: f64) -> f64 {
    if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
}

fn to_gamma(value: f64) -> f64 {
    if value <= 0.003_130_8 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 }
}

fn to_linear_rgb([lightness, chroma, hue]: Oklch) -> [f64; 3] {
    let a = chroma * hue.cos();
    let b = chroma * hue.sin();
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);

    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ]
}

fn fits_gamut(rgb: [f64; 3]) -> bool {
    rgb.iter().all(|value| *value > -0.0005 && *value < 1.0005)
}

pub(crate) fn to_oklch(color: Rgb) -> Oklch {
    let [r, g, b] = color.channels().map(|value| to_linear(value / 255.0));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
    let b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;

    [0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s, a.hypot(b), b.atan2(a)]
}

/// The closest colour that a screen can show, with the same hue.
pub(crate) fn to_rgb([lightness, chroma, hue]: Oklch) -> Rgb {
    let l = lightness.clamp(0.0, 1.0);
    let mut c = chroma.max(0.0);
    let mut rgb = to_linear_rgb([l, c, hue]);

    while c > 0.002 && !fits_gamut(rgb) {
        c *= 0.94;
        rgb = to_linear_rgb([l, c, hue]);
    }

    Rgb::from_channels(rgb.map(|value| to_gamma(value).clamp(0.0, 1.0) * 255.0))
}

const GREY: f64 = 0.03;

fn across(from: Oklch, to: Oklch, amount: f64) -> Oklch {
    let a = lerp(from[1] * from[2].cos(), to[1] * to[2].cos(), amount);
    let b = lerp(from[1] * from[2].sin(), to[1] * to[2].sin(), amount);

    [lerp(from[0], to[0], amount), a.hypot(b), b.atan2(a)]
}

fn around(from: Oklch, to: Oklch, amount: f64) -> Oklch {
    [
        lerp(from[0], to[0], amount),
        lerp(from[1], to[1], amount),
        from[2] + turn_between(from[2], to[2]) * amount,
    ]
}

/// Two vivid colours travel around the hue circle, so they never meet in grey.
/// A grey is at its centre: from there, or to there, the way is straight.
pub(crate) fn mix(from: Rgb, to: Rgb, amount: f64) -> Rgb {
    let start = to_oklch(from);
    let end = to_oklch(to);
    let path = if start[1].min(end[1]) < GREY { across } else { around };

    to_rgb(path(start, end, amount))
}

/// A colour under a thin coat of another, as a browser would paint it.
pub(crate) fn coated(color: Rgb, coat: Rgb, amount: f64) -> Rgb {
    let over = coat.channels();
    let mut channels = color.channels();

    for (value, over) in channels.iter_mut().zip(over) {
        *value = lerp(*value, over, amount);
    }

    Rgb::from_channels(channels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_read_names_and_hex_values() {
        assert_eq!("mint".parse(), Ok(Rgb::hex(0x6f_e3bd)));
        assert_eq!("#FA0".parse(), Ok(Rgb::hex(0xff_aa00)));
        assert_eq!("#3b6cff".parse::<Rgb>().map(|color| color.to_string()), Ok("#3b6cff".into()));

        for wrong in ["", "#", "#12", "#12345", "#ggg", "#ñ1", "minty"] {
            assert!(wrong.parse::<Rgb>().is_err(), "{wrong} is not a colour");
        }
    }
}
