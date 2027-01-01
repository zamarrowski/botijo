use super::{
    fur::{coat_path, tuft, wisp},
    fuzz::fluff,
    nodes::{Attr, attrs, id, url},
    scene::Scene,
};
use crate::render::{fabric::hollow_of, finishes::Finish, fur::Stroke, fuzz::SOFT};

/// Measures on the canvas, instead of as a share of whatever they paint.
const SCREEN: &str = "userSpaceOnUse";

/// The way the light falls on every body.
fn along() -> [Attr; 4] {
    attrs!["x1" => 24.0, "y1" => 12.0, "x2" => 76.0, "y2" => 102.0]
}

/// Puts a tuft on every point of a path. Markers are the shortest way to.
fn wearing(tuft: &'static str) -> [Attr; 2] {
    attrs!["marker-mid" => tuft, "marker-end" => tuft]
}

impl Scene<'_> {
    /// Gradients, clips and filters the drawing refers to.
    pub(super) fn defs(&mut self) {
        let recipe = self.recipe;
        let has_shadow = self.rig.shadow;

        self.tag_with("defs", &[], |scene| {
            scene.body_paint();

            if has_shadow {
                scene.shadow_paint();
            }

            if recipe.rim > 0.0 {
                scene.volume_paints();
            }

            if recipe.polish > 0.0 {
                scene.polish_paints();
            }
        });
    }

    /// Stops of a gradient with the tones of a bot: the one of each stop, where
    /// it goes and how much it covers.
    fn stops(&mut self, stops: &[(&'static str, f64, f64)]) {
        for (tone, offset, opacity) in stops {
            self.live(tone, "stop", &attrs!["offset" => *offset, "stop-opacity" => *opacity]);
        }
    }

    /// Stops of a white gradient: where each one goes and how much it covers.
    fn whites(&mut self, stops: &[[f64; 2]]) {
        for [offset, opacity] in stops {
            self.tag(
                "stop",
                &attrs!["offset" => *offset, "stop-color" => "#fff", "stop-opacity" => *opacity],
            );
        }
    }

    /// A gradient that stays where it is, however the body moves over it.
    fn gradient(
        &mut self,
        name: &str,
        id: &'static str,
        place: &[Attr],
        stops: impl FnOnce(&mut Self),
    ) {
        let attrs = [&attrs!["id" => id, "gradientUnits" => SCREEN], place].concat();

        self.tag_with(name, &attrs, stops);
    }

    fn body_paint(&mut self) {
        let [lit, base, deep] = self.recipe.body;
        let place = attrs!["cx" => 34.0, "cy" => 24.0, "r" => 72.0];

        self.gradient("radialGradient", id!("b"), &place, |scene| {
            scene.stops(&[("lit", 0.0, lit), ("base", 0.5, base), ("deep", 1.0, deep)]);
        });
    }

    fn shadow_paint(&mut self) {
        self.tag_with("radialGradient", &attrs!["id" => id!("d")], |scene| {
            scene.stops(&[("dark", 0.0, 0.8), ("dark", 0.55, 0.32), ("dark", 1.0, 0.0)]);
        });
    }

    fn volume_paints(&mut self) {
        self.gradient("linearGradient", id!("r"), &along(), |scene| {
            scene.stops(&[
                ("rim", 0.0, 0.85),
                ("rim", 0.36, 0.0),
                ("dark", 0.42, 0.0),
                ("dark", 0.9, 1.0),
            ]);
        });

        match self.rig.finish {
            Finish::Crochet => self.knitted_paints(),
            Finish::Plush | Finish::Fuzz => self.hairy_paints(),
            _ => self.smooth_paints(),
        }
    }

    /// The light inside a body, if it is on.
    fn light_paint(&mut self) {
        if !self.has("light") {
            return;
        }

        let place = attrs!["cx" => 50.0, "cy" => 52.0, "r" => 46.0];

        self.gradient("radialGradient", id!("l"), &place, |scene| {
            scene.stops(&[("rim", 0.0, 0.9), ("rim", 1.0, 0.0)]);
        });
    }

    /// The edge of the body, for everything that needs it from here on.
    fn skin_path(&mut self) {
        self.live("skin", "path", &attrs!["id" => id!("p")]);
    }

    fn clip(&mut self) {
        self.tag_with("clipPath", &attrs!["id" => id!("c")], Self::skin_path);
    }

    /// `aside` and `above` are how far it reaches out of what it blurs, in
    /// hundredths.
    fn blur(&mut self, id: &'static str, amount: f64, [aside, above]: [f64; 2]) {
        let filter = attrs![
            "id" => id,
            "x" => format!("-{aside}%"),
            "y" => format!("-{above}%"),
            "width" => format!("{}%", 100.0 + aside * 2.0),
            "height" => format!("{}%", 100.0 + above * 2.0),
            "color-interpolation-filters" => "sRGB",
        ];

        self.tag_with("filter", &filter, |scene| {
            scene.tag("feGaussianBlur", &attrs!["stdDeviation" => amount]);
        });
    }

    fn hollow_blur(&mut self) {
        if let Some(blur) = hollow_of(self.rig.small).blur {
            self.blur(id!("f"), blur, [20.0, 100.0]);
        }
    }

    /// The lights of a smooth body, and what clips them.
    fn smooth_paints(&mut self) {
        self.gradient("linearGradient", id!("e"), &along(), |scene| {
            scene.stops(&[
                ("rim", 0.0, 1.0),
                ("rim", 0.33, 0.0),
                ("glow", 0.5, 0.0),
                ("glow", 0.9, 1.0),
            ]);
        });
        self.light_paint();
        self.clip();

        if !self.rig.small {
            self.blur(id!("f"), 4.4, [10.0, 10.0]);
            self.blur(id!("h"), 1.5, [4.0, 4.0]);
        }
    }

    fn knitted_paints(&mut self) {
        self.light_paint();
        self.clip();
        self.yarn_paints();
        self.hollow_blur();
    }

    /// The cut edge and the threads of a plush or of a fluffy body.
    fn hairy_paints(&mut self) {
        let small = self.rig.small;
        let is_fuzz = self.rig.finish == Finish::Fuzz;
        let [middle, end] = wearing(url!("k"));
        let mask = [
            &attrs![
                "id" => id!("c"),
                "maskUnits" => SCREEN,
                "mask-type" => "alpha",
                "fill" => "#fff",
            ],
            &[middle, end][..],
        ]
        .concat();

        self.light_paint();
        self.tuft_paint(id!("k"), &if is_fuzz { fluff(small) } else { tuft(small) });

        if is_fuzz {
            self.fuzz_paints();
        } else {
            if !small {
                self.tuft_paint(id!("w"), &wisp());
            }

            self.tag("path", &attrs!["id" => id!("h"), "d" => coat_path(small)]);
        }

        self.live_with("fabric", "mask", &mask, |scene| {
            scene.skin_path();

            if is_fuzz {
                scene.soften();
            } else if !small {
                scene.wisps();
            }
        });
        self.hollow_blur();
    }

    /// What grows on each point of an edge, turned as the edge goes there.
    fn tuft_paint(&mut self, id: &'static str, tuft: &[Attr]) {
        let marker = attrs![
            "id" => id,
            "orient" => "auto",
            "markerUnits" => SCREEN,
            "overflow" => "visible",
            "fill" => "#fff",
        ];

        self.tag_with("marker", &marker, |scene| scene.tag("path", tuft));
    }

    /// Long hair, which swings loose. Some programs draw no hair on a path that
    /// has no fill at all.
    fn wisps(&mut self) {
        let [middle, end] = wearing(url!("w"));
        let [clear] = attrs!["fill-opacity" => 0.0];

        self.live_with("wisps", "g", &[clear, middle, end], |scene| scene.outline(&[]));
    }

    /// The edge of a body fades away among the fluff that grows on it.
    fn soften(&mut self) {
        for Stroke { width, opacity } in SOFT {
            self.outline(&attrs![
                "fill" => "none",
                "stroke" => "#fff",
                "stroke-width" => width,
                "stroke-opacity" => opacity,
                "marker-mid" => "none",
                "marker-end" => "none",
            ]);
        }
    }

    fn polish_paints(&mut self) {
        let streak = attrs!["id" => id!("s"), "x1" => 0.2, "y1" => -0.2, "x2" => 0.8, "y2" => 1.25];

        self.tag_with("linearGradient", &streak, |scene| {
            scene.whites(&[[0.0, 1.0], [1.0, 0.12]]);
        });

        if self.has("gleam") {
            let place = attrs!["x1" => -53.8, "y1" => 45.0, "x2" => -21.8, "y2" => 53.0];

            self.gradient("linearGradient", id!("g"), &place, |scene| {
                scene.whites(&[[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]]);
            });
        }
    }
}
