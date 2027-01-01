use super::color::Rgb;
use crate::names::named;

named! {
    /// Every built-in colour. Light, shadow and eyes are worked out from it.
    pub enum Color ("color") {
        /// A warm orange.
        Tangerine = "tangerine",
        /// A golden yellow.
        Honey = "honey",
        /// A yellowish green.
        Lime = "lime",
        /// A plain green.
        Leaf = "leaf",
        /// A pale green.
        Mint = "mint",
        /// A bluish green.
        Teal = "teal",
        /// A light blue.
        Sky = "sky",
        /// A deep blue.
        Cobalt = "cobalt",
        /// A deep violet.
        Grape = "grape",
        /// A pale violet.
        Lilac = "lilac",
        /// A bright pink.
        Bubblegum = "bubblegum",
        /// A reddish pink.
        Rose = "rose",
        /// A plain red.
        Cherry = "cherry",
        /// A pale orange.
        Peach = "peach",
        /// An off-white.
        Milk = "milk",
        /// Almost black.
        Ink = "ink",
    }
}

impl Color {
    /// The colour itself.
    pub const fn rgb(self) -> Rgb {
        Rgb::hex(match self {
            Self::Tangerine => 0xff_7f32,
            Self::Honey => 0xff_c02e,
            Self::Lime => 0xa5_dc3a,
            Self::Leaf => 0x3e_cb6b,
            Self::Mint => 0x6f_e3bd,
            Self::Teal => 0x14_b8b0,
            Self::Sky => 0x45_b6ff,
            Self::Cobalt => 0x3b_6cff,
            Self::Grape => 0x84_57ff,
            Self::Lilac => 0xb9_a2ff,
            Self::Bubblegum => 0xff_7cc0,
            Self::Rose => 0xff_5c86,
            Self::Cherry => 0xf4_3f4b,
            Self::Peach => 0xff_a78c,
            Self::Milk => 0xf4_eee4,
            Self::Ink => 0x2b_2e3a,
        })
    }
}
