use super::{
    nodes::{Attr, attrs, href, id, print, url},
    numbers::sharp,
    path::write_outline,
    scene::Scene,
};
use crate::{
    core::{
        color::{Rgb, coated},
        geometry::{Point, round},
        sculpt::DIRECTIONS,
    },
    render::{
        badge::{Badge, Pin},
        crochet,
        finishes::Finish,
        fur::{self, FINE, FINE_SHEEN, Hem, fine_hair_of},
        tones::Tones,
    },
};

/// Short reflections that follow the bends of a sign.
const fn glint_of(kind: Badge) -> &'static str {
    match kind {
        Badge::Hidden => "",
        Badge::Dot => "M-7-2Q-5-7-.8-7",
        Badge::Question => "M-8.8-7.1Q-6-13.3 1-13M-1.8 10.8q.4-1.1 1.6-1.4",
        Badge::Exclamation => "M-1-4.9Q-.9-11.7 1-12.1M-6 10.2q.5-1.4 1.9-1.5",
        Badge::Warning => "M-2.5-6.4Q-3.2-11.3-.7-11.7M-1.9 10q.2-1.2 1.6-1.6",
        Badge::Error => "M-10.6-7C-12-9-10-11.9-7.4-10.3M3.6-7.5l3.2-2.7",
        Badge::Success => "M-11.4-3.3Q-10-5.2-7.7-3.4M3.3-4.3Q7.7-9.3 11-9.9",
        Badge::Info => "M-3.6-11Q-3.2-13-1.4-13.6M-2.9 4Q-3-1-.6-1",
    }
}

/// One path lets the sign and its detached dot share a single gradient.
fn cut_of(Pin { outline, dot, .. }: &Pin) -> String {
    let mut cut = String::new();

    write_outline(&mut cut, outline, "Z");

    let Some([x, y, radius]) = dot else { return cut };
    let [left, y, radius, far, back] =
        [round(x - radius), *y, *radius, 2.0 * radius, -2.0 * radius].map(print);
    let arc = format!("a{radius} {radius} 0 1 0 ");

    cut + &format!("M{left} {y}{arc}{far} 0{arc}{back} 0Z")
}

/// The edge of the dot of a sign, if it has one.
fn spot_of(pin: &Pin) -> Vec<Point> {
    pin.dot.map_or_else(Vec::new, |[x, y, radius]| {
        DIRECTIONS.iter().map(|[across, down]| [x + across * radius, y + down * radius]).collect()
    })
}

impl Scene<'_> {
    /// Only its place and its opacity change while the bot moves.
    pub(super) fn badge(&mut self, pin: &Pin) {
        self.live_with("badge", "g", &attrs!["pointer-events" => "none"], |scene| {
            if pin.gap > 0.0 { scene.plain_sign(pin) } else { scene.raised_sign(pin) }
        });
    }

    fn sign_path(&mut self, pin: &Pin) {
        self.tag("path", &attrs!["id" => id!("pin"), "d" => cut_of(pin)]);
    }

    /// The whole sign once more.
    fn sign(&mut self, attrs: &[Attr]) {
        self.tag("use", &[&attrs!["href" => href!("pin")], attrs].concat());
    }

    /// A sign in a single colour, with some space around it.
    fn plain_sign(&mut self, pin: &Pin) {
        let Pin { border_width, gap, color, .. } = *pin;

        self.tag_with("defs", &[], |scene| {
            scene.sign_path(pin);
            scene.tag_with("mask", &attrs!["id" => id!("gap")], |scene| {
                let all = attrs![
                    "x" => -100.0,
                    "y" => -100.0,
                    "width" => 300.0,
                    "height" => 300.0,
                    "fill" => "#fff",
                ];
                // Around the strokes as they are, including the space inside
                // of an outlined sign.
                let hole = attrs![
                    "href" => href!("pin"),
                    "fill" => "#000",
                    "stroke" => "#000",
                    "stroke-width" => border_width + 2.0 * gap,
                ];

                scene.tag("rect", &all);
                scene.live("badge", "use", &hole);
            });
        });

        if border_width > 0.0 {
            self.sign(&attrs!["fill" => "none", "stroke" => color, "stroke-width" => border_width]);
        } else {
            self.sign(&attrs!["fill" => color]);
        }
    }

    /// A sign with volume, made of the same as the body.
    fn raised_sign(&mut self, pin: &Pin) {
        let is_glass = self.rig.finish == Finish::Glass;
        let is_fabric = self.recipe.fabric;
        let is_small = self.rig.small;

        self.tag_with("defs", &[], |scene| {
            scene.sign_path(pin);
            scene.sign_paints(&pin.colors);
        });
        self.sign(&attrs![
            "fill" => "#280f3b",
            "transform" => "translate(-.6 1.55)",
            "opacity" => if is_glass { 0.15 } else { 0.28 },
            "filter" => (!is_small).then_some(url!("cast")),
        ]);

        if is_fabric {
            self.sign_hem(pin);
        }

        self.sign(&attrs![
            "fill" => url!("tone"),
            "opacity" => if is_glass { 0.68 } else { 1.0 },
        ]);
        self.tag_with("g", &attrs!["clip-path" => url!("edge")], |scene| {
            if is_fabric {
                scene.sign_texture(&pin.colors);
            }

            scene.sign_lights(pin);
        });
    }

    /// Its dye, the edge that clips its lights and the blur of its shadow.
    fn sign_paints(&mut self, colors: &Tones) {
        let dye = attrs!["id" => id!("tone"), "cx" => 0.25, "cy" => 0.12, "r" => 0.91];

        self.tag_with("radialGradient", &dye, |scene| {
            let stops =
                [(0.0, colors.lit), (0.47, colors.base), (0.84, colors.deep), (1.0, colors.dark)];

            for (offset, color) in stops {
                scene.tag("stop", &attrs!["offset" => offset, "stop-color" => color]);
            }
        });
        self.tag_with("clipPath", &attrs!["id" => id!("edge")], |scene| scene.sign(&[]));

        if self.rig.small {
            return;
        }

        let cast = attrs![
            "id" => id!("cast"),
            "filterUnits" => "userSpaceOnUse",
            "x" => -24.0,
            "y" => -24.0,
            "width" => 48.0,
            "height" => 48.0,
        ];

        self.tag_with("filter", &cast, |scene| {
            scene.tag("feGaussianBlur", &attrs!["stdDeviation" => 1.05]);
        });
    }

    /// What sticks out of a sign made of fabric: hair, loops or loose fluff.
    fn sign_hem(&mut self, pin: &Pin) {
        let Hem { dashes, stroke } = match self.rig.finish {
            Finish::Fuzz => return self.hem(pin, &spot_of(pin)),
            Finish::Crochet => crochet::HEM,
            _ => fur::HEM,
        };
        let dashes: Vec<String> = dashes.iter().map(|dash| sharp(*dash)).collect();

        self.sign(&attrs![
            "fill" => "none",
            "stroke" => pin.colors.base,
            "stroke-linecap" => "round",
            "stroke-dasharray" => dashes.join(" "),
            "stroke-width" => stroke.width,
            "opacity" => stroke.opacity,
        ]);
    }

    /// The same threads as the body, cut finer for the smaller silhouette.
    fn sign_texture(&mut self, colors: &Tones) {
        match self.rig.finish {
            Finish::Crochet => self.swatch(colors.dark, colors.rim),
            Finish::Fuzz => self.lint(colors.dark, colors.rim),
            _ => {
                let hair = attrs![
                    "transform" => format!("scale({})", sharp(FINE)),
                    "fill" => "none",
                    "stroke" => fine_hair_of(colors),
                    "stroke-opacity" => FINE_SHEEN,
                ];

                self.tag_with("g", &hair, Self::hairs);
            }
        }
    }

    /// The light along its edge and, if it is polished, a reflection.
    fn sign_lights(&mut self, pin: &Pin) {
        let polish = self.recipe.polish;
        let opacity = match self.rig.finish {
            Finish::Glass => 0.87,
            Finish::Fuzz => 0.12,
            finish if finish.is_fabric() => 0.28,
            _ => 0.55,
        };

        self.sign(&attrs![
            "transform" => "translate(.42 .95)",
            "fill" => "none",
            "stroke" => coated(pin.colors.rim, Rgb::WHITE, 0.57),
            "stroke-width" => 1.5,
            "opacity" => opacity,
        ]);

        if polish > 0.0 {
            self.tag(
                "path",
                &attrs![
                    "d" => glint_of(pin.kind),
                    "fill" => "none",
                    "stroke" => "#fff",
                    "stroke-linejoin" => "round",
                    "stroke-linecap" => "round",
                    "stroke-width" => 1.56,
                    "opacity" => polish * 0.88,
                ],
            );
        }
    }
}
