use crate::names::named;

named! {
    /// Every material a bot can be made of.
    pub enum Finish ("finish") {
        /// Shiny vinyl.
        Gloss = "gloss",
        /// Vinyl without reflections.
        Matte = "matte",
        /// Mother-of-pearl.
        Pearl = "pearl",
        /// Coloured glass. You can see what is behind.
        Glass = "glass",
        /// One plain colour.
        Flat = "flat",
        /// Only an outline.
        Line = "line",
        /// Short plush.
        Plush = "plush",
        /// Knitted, stitch by stitch.
        Crochet = "crochet",
        /// Needle-felted wool.
        Fuzz = "fuzz",
    }
}

/// How a material takes the light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Recipe {
    /// Opacity of the body: where the light falls, in the middle and away.
    pub(crate) body: [f64; 3],
    /// Strength of the light and the shadow that make it look round.
    pub(crate) rim: f64,
    /// Strength of the thin light along the edge.
    pub(crate) edge: f64,
    /// Strength of the reflections.
    pub(crate) polish: f64,
    /// A textured surface that turns with the body, even on a round bot.
    pub(crate) fabric: bool,
}

const SOLID: [f64; 3] = [1.0; 3];

impl Finish {
    pub(crate) const fn recipe(self) -> Recipe {
        let [body, [rim, edge, polish]] = match self {
            Self::Gloss => [SOLID, [1.0, 1.0, 0.85]],
            Self::Matte => [SOLID, [0.72, 0.3, 0.0]],
            Self::Pearl => [SOLID, [1.0, 1.0, 1.0]],
            Self::Glass => [[0.42, 0.26, 0.5], [0.85, 1.0, 0.95]],
            Self::Flat | Self::Line => [SOLID, [0.0; 3]],
            Self::Plush | Self::Crochet | Self::Fuzz => [SOLID, [1.0, 0.0, 0.0]],
        };

        Recipe { body, rim, edge, polish, fabric: self.is_fabric() }
    }

    /// Whether it is made of threads or hair, which turn with the body.
    pub const fn is_fabric(self) -> bool {
        matches!(self, Self::Plush | Self::Crochet | Self::Fuzz)
    }
}

#[expect(clippy::derivable_impls, reason = "`named!` has no room for `#[default]`")]
impl Default for Finish {
    fn default() -> Self {
        Self::Gloss
    }
}
