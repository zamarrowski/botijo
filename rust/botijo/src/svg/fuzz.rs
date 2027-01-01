use std::sync::LazyLock;

use super::{
    nodes::{Attrs, attrs, href, id, stroke_attrs, url},
    path::{from_to, write_all},
    scene::Scene,
};
use crate::{
    core::{color::Rgb, geometry::Point},
    render::{
        badge::Pin,
        fur::Stroke,
        fuzz::{
            FELT_SHADE, FELT_SHINE, Fibre, LINT_SHADE, LINT_SHINE, LINT_TURN, Place, SMALL_LINT,
            TENTH, TILE, fluff_of, fluff_stroke, hem_of, hem_stroke, lint, patch_of, tiles,
        },
    },
};

/// Fibres one after another, each one from its own root.
fn fibres_path(fibres: &[Fibre]) -> String {
    let mut path = String::with_capacity(fibres.len() * 24);

    for [root, bend, tip] in fibres {
        path.push('M');
        write_all(&mut path, &[*root]);
        path.push('q');
        write_all(&mut path, &[from_to(*root, *bend), from_to(*root, *tip)]);
    }

    path
}

/// Fibres that grow from a point, each one written from the tip of the last.
fn tuft_path(fibres: &[Fibre]) -> String {
    let mut path = String::with_capacity(fibres.len() * 24);
    let mut last: Point = [0.0; 2];

    for [root, bend, tip] in fibres {
        path.push('m');
        write_all(&mut path, &[from_to(last, *root)]);
        path.push('q');
        write_all(&mut path, &[from_to(*root, *bend), from_to(*root, *tip)]);
        last = *tip;
    }

    path
}

/// The patch that covers every bot, which is only written once.
fn patch_path(small: bool) -> &'static str {
    static PATCH: LazyLock<String> = LazyLock::new(|| fibres_path(patch_of(false)));
    static SMALL_PATCH: LazyLock<String> = LazyLock::new(|| fibres_path(patch_of(true)));

    if small { &SMALL_PATCH } else { &PATCH }
}

/// What grows on each point of the edge of a fluffy body.
pub(super) fn fluff(small: bool) -> Attrs {
    static FLUFF: LazyLock<String> = LazyLock::new(|| tuft_path(fluff_of(false)));
    static SMALL_FLUFF: LazyLock<String> = LazyLock::new(|| tuft_path(fluff_of(true)));

    let path: &'static str = if small { &SMALL_FLUFF } else { &FLUFF };
    let Stroke { width, opacity } = fluff_stroke(small);

    attrs![
        "d" => path,
        "transform" => format!("scale({TENTH})"),
        "fill" => "none",
        "stroke" => "#fff",
        "stroke-linecap" => "round",
        "stroke-width" => width,
        "stroke-opacity" => opacity,
    ]
    .into()
}

/// How fibres of a colour are drawn.
fn dyed(color: Rgb, stroke: Stroke) -> Attrs {
    let [width, opacity] = stroke_attrs(stroke);
    let [stroke] = attrs!["stroke" => color];

    vec![stroke, width, opacity]
}

/// How far a body can be from its middle, however the felt slides.
const FAR: f64 = 68.0;

impl Scene<'_> {
    /// Fluff, and the felt under it.
    pub(super) fn fuzz_paints(&mut self) {
        let small = self.rig.small;
        let path = patch_path(small);

        self.tag("path", &attrs!["id" => id!("h"), "d" => path, "fill" => "none"]);

        if !small {
            self.felt_paint();
        }
    }

    /// Dark fibres under others in the light, which leave no skin in sight.
    /// Only a square of it is drawn, or so many would take far too long.
    fn felt_paint(&mut self) {
        let square = attrs![
            "id" => id!("v"),
            "patternUnits" => "userSpaceOnUse",
            "x" => TILE / -2.0,
            "y" => TILE / -2.0,
            "width" => TILE,
            "height" => TILE,
        ];
        let [shade, shine] = [FELT_SHADE, FELT_SHINE].map(stroke_attrs);

        self.tag_with("pattern", &square, |scene| {
            scene.live_with("shade", "g", &shade, |scene| {
                let patches = attrs!["id" => id!("u"), "transform" => format!("scale({TENTH})")];

                scene.tag_with("g", &patches, |scene| tiles().for_each(|at| scene.tile(at)));
            });
            scene.live_with("shine", "g", &shine, |scene| {
                scene.tag("use", &attrs!["href" => href!("u"), "transform" => "rotate(90)"]);
            });
        });
    }

    /// A patch of a square of felt.
    fn tile(&mut self, [x, y]: Point) {
        self.tag("use", &attrs!["href" => href!("h"), "x" => x, "y" => y]);
    }

    /// What is under the fluff of a body.
    pub(super) fn felt(&mut self) {
        self.live_with("felt", "g", &[], |scene| {
            scene.tag(
                "rect",
                &attrs![
                    "x" => -FAR,
                    "y" => -FAR,
                    "width" => FAR * 2.0,
                    "height" => FAR * 2.0,
                    "fill" => url!("v"),
                ],
            );
        });
    }

    /// Fluff all around, each patch turned so that no two look the same.
    pub(super) fn fluff(&mut self, patches: impl IntoIterator<Item = Place>) {
        for Place { around, far, scale: [flat, size], spin } in patches {
            let place =
                format!("rotate({around}) translate({far}) scale({flat:.3} {size}) rotate({spin})");

            self.tag("use", &attrs!["href" => href!("h"), "transform" => place]);
        }
    }

    /// The same fluff on a sign: fibres in the light over dark ones.
    pub(super) fn lint(&mut self, dark: Rgb, rim: Rgb) {
        if self.rig.small {
            self.tag_with("g", &dyed(rim, SMALL_LINT), |scene| scene.fluff(lint()));

            return;
        }

        self.tag_with("g", &dyed(dark, LINT_SHADE), |scene| {
            scene.tag_with("g", &attrs!["id" => id!("x")], |scene| scene.fluff(lint()));
        });

        let mut again: Attrs =
            attrs!["href" => href!("x"), "transform" => format!("rotate({LINT_TURN})")].into();

        again.extend(dyed(rim, LINT_SHINE));
        self.tag("use", &again);
    }

    /// Short fibres all along the edge of a sign.
    pub(super) fn hem(&mut self, pin: &Pin, spot: &[Point]) {
        let small = self.rig.small;
        let [sign, dot] = [&pin.outline, spot].map(|edge| fibres_path(&hem_of(edge, small)));
        let Stroke { width, opacity } = hem_stroke(small);

        self.tag(
            "path",
            &attrs![
                "d" => sign + &dot,
                "transform" => "scale(.1)",
                "fill" => "none",
                "stroke" => url!("tone"),
                "stroke-linecap" => "round",
                "stroke-width" => width,
                "stroke-opacity" => opacity,
            ],
        );
    }
}
