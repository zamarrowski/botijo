use std::f64::consts::PI;

use super::{
    nodes::{attrs, href, id, print, stroke_attrs, url},
    numbers::fine,
    path::{amid, from_to, write_all},
    scene::Scene,
};
use crate::{
    core::{
        color::Rgb,
        geometry::{Point, whole},
    },
    render::crochet::{
        BOLD, COUNTS, FINE, GAP_SHADE, HEIGHT, Round, SWATCH, TENTH, TWIST, Twist, WIDTH,
    },
};

/// How the stitches of a round are called, by how many of them it has.
pub(super) struct Names {
    /// The parts of the drawing that change as the body turns.
    pub(super) strands: &'static str,
    pub(super) fibres: &'static str,
    id: &'static str,
    link: &'static str,
}

pub(super) const fn names_of(count: usize) -> Names {
    match count {
        13 => Names { strands: "strand13", fibres: "fibre13", id: id!("13"), link: href!("13") },
        8 => Names { strands: "strand8", fibres: "fibre8", id: id!("8"), link: href!("8") },
        _ => Names { strands: "strand5", fibres: "fibre5", id: id!("5"), link: href!("5") },
    }
}

/// Outlines that go through the middles of their sides, as their corners bend
/// them.
pub(super) fn strands_path(strands: &[[Point; 4]]) -> String {
    let mut path = String::with_capacity(strands.len() * 48);

    for strand in strands {
        let [first, second, third, fourth] = *strand;
        let start = amid(fourth, first);
        let middles = [amid(first, second), amid(second, third), amid(third, fourth), start];
        let corner = first.map(whole);

        path.push('M');
        write_all(&mut path, &[start]);
        path.push('q');
        write_all(&mut path, &[from_to(start, corner), from_to(start, middles[0])]);
        path.push('t');
        write_all(&mut path, &[0, 1, 2].map(|at| from_to(middles[at], middles[at + 1])));
    }

    path
}

/// Straight lines.
pub(super) fn fibres_path(fibres: &[[Point; 2]]) -> String {
    let mut path = String::with_capacity(fibres.len() * 16);

    for fibre in fibres {
        let [from, to] = fibre.map(|end| end.map(whole));

        path.push('M');
        write_all(&mut path, &[from]);
        path.push('l');
        write_all(&mut path, &[from_to(from, to)]);
    }

    path
}

/// What is left between the strands of a stitch and those around it. It is the
/// same as [`GAPS`](crate::render::crochet::GAPS).
const GAPS: &str = "M50 0L43 17L52 60L50 83h8L56 60L65 17L58 0Z\
    M0 0h3L2 20L11 62L4 83H0Z\
    M108 0h-3l1 20L97 62l7 21h4Z";

/// The part whose colour the fibres take.
const fn tone_of(is_lit: bool) -> &'static str {
    if is_lit { "shine" } else { "shade" }
}

impl Scene<'_> {
    /// The stitches of the rounds with that many, which share them.
    fn ring(&mut self, names: &Names) {
        let small = self.rig.small;

        self.tag_with("g", &attrs!["id" => names.id], |scene| {
            scene.live(names.strands, "path", &attrs!["stroke" => "none"]);

            if !small {
                scene.live(names.fibres, "path", &[]);
            }
        });
    }

    fn round(&mut self, Round { count, middle: [x, y], half, tall, .. }: &Round) {
        let wide = (half * PI) / WIDTH / *count as f64;
        let [wide, tall, x, y] = [wide, tall / HEIGHT, *x, *y].map(fine);

        self.tag(
            "use",
            &attrs![
                "href" => names_of(*count).link,
                "transform" => format!("matrix({wide} 0 0 {tall} {x} {y})"),
            ],
        );
    }

    fn rounds(&mut self) {
        let rounds = self.frame.weave.map(|weave| weave.rounds(&self.rig.figure.mold));

        for round in rounds.iter().flatten() {
            self.round(round);
        }
    }

    /// The yarn of a body, which lets its dye through.
    pub(super) fn yarn_paints(&mut self) {
        let mask = attrs![
            "id" => id!("q"),
            "maskUnits" => "userSpaceOnUse",
            "mask-type" => "alpha",
            "fill" => "#fff",
        ];

        for names in COUNTS.map(names_of) {
            if self.has(names.strands) {
                self.ring(&names);
            }
        }

        self.live_with("fabric", "mask", &mask, |scene| {
            scene.live_with("pelt", "g", &[], |scene| {
                scene.tag_with("g", &attrs!["id" => id!("z")], Scene::rounds);
            });
        });
    }

    /// Strands dyed like the body, and the fibres twisted into them.
    pub(super) fn yarn(&mut self) {
        let dye = attrs!["fill" => url!("b"), "mask" => url!("q")];
        let twists = if self.rig.small { &[][..] } else { &TWIST };

        self.tag_with("g", &dye, Scene::sheet);
        self.live_with("pelt", "g", &[], |scene| {
            for twist in twists {
                scene.twist(twist);
            }
        });
    }

    fn twist(&mut self, Twist { is_lit, aside, stroke }: &Twist) {
        let [shift] = attrs!["transform" => format!("translate({aside})")];
        let [width, opacity] = stroke_attrs(*stroke);

        self.live_with(tone_of(*is_lit), "g", &[shift, width, opacity], |scene| {
            scene.tag("use", &attrs!["href" => href!("z"), "fill" => "none"]);
        });
    }

    /// A flat piece of the same yarn, for a sign. Its stitches never turn.
    pub(super) fn swatch(&mut self, dark: Rgb, light: Rgb) {
        let yarn = attrs![
            "id" => id!("yarn"),
            "patternUnits" => "userSpaceOnUse",
            "width" => WIDTH,
            "height" => HEIGHT,
            "patternTransform" => format!("scale({FINE})"),
        ];

        let gaps = attrs!["d" => GAPS, "fill" => dark, "fill-opacity" => GAP_SHADE];
        let threads = TWIST.map(|Twist { is_lit, aside, stroke }| {
            attrs![
                "d" => fibres_path(&SWATCH),
                "stroke" => if is_lit { light } else { dark },
                "transform" => format!("translate({})", print(aside / TENTH)),
                "stroke-width" => stroke.width * BOLD,
                "stroke-opacity" => stroke.opacity,
            ]
        });

        self.tag_with("pattern", &yarn, |scene| {
            scene.tag("path", &gaps);

            for thread in &threads {
                scene.tag("path", thread);
            }
        });
        self.tag("circle", &attrs!["r" => 20.0, "fill" => url!("yarn")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::crochet;

    /// Where a path with straight sides goes.
    fn corners_of(path: &str) -> Vec<Point> {
        let letters = path.matches(char::is_alphabetic);
        let places = path.split(char::is_alphabetic).skip(1);
        let mut last: Point = [0.0; 2];

        letters
            .zip(places)
            .map(|(letter, place)| {
                let numbers: Vec<f64> =
                    place.split(' ').map(|number| number.parse().expect("a number")).collect();

                last = match letter {
                    "h" => [last[0] + numbers[0], last[1]],
                    "H" => [numbers[0], last[1]],
                    "l" => [last[0] + numbers[0], last[1] + numbers[1]],
                    _ => [numbers[0], numbers[1]],
                };
                last
            })
            .collect()
    }

    #[test]
    fn should_leave_the_gaps_that_others_paint() {
        let outlines: Vec<Vec<Point>> = GAPS.split_terminator('Z').map(corners_of).collect();

        assert_eq!(outlines, crochet::GAPS);
    }
}
