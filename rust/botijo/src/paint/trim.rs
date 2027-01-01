use super::{
    crochet::swatch,
    fuzz::tangle,
    plush::comb,
    stamp::{Mark, Stamp},
    stencil::Stencil,
    thread::Needle,
    view::{Place as _, View, turn_by},
};
use crate::{
    core::{
        geometry::{Point, TAU},
        matrix::SAME,
        sculpt::DIRECTIONS,
    },
    render::{
        badge::Pin,
        crochet,
        finishes::Finish,
        fur::{self, FINE, FINE_SHEEN, Hem, Stroke},
        fuzz::{LINT_SHADE, LINT_SHINE, LINT_TURN, SMALL_LINT, TENTH, hem_of, hem_stroke, lint},
        rig::Rig,
    },
};

/// Room for what sticks out of a sign.
const ROOM: f64 = 2.0;

/// What covers a sign made of fabric, and what sticks out of it. Signs go from
/// one place to another but they never turn, so it is all drawn once for each
/// size.
#[derive(Clone, Debug, Default)]
pub(super) struct Trim {
    needle: Needle,
    pub(super) hem: Stamp,
    /// Threads in the shade, and others in the light on top of them.
    pub(super) dark: Stamp,
    pub(super) light: Stamp,
}

impl Trim {
    /// Draws it for what takes some pixels for each unit, unless it is already
    /// there.
    pub(super) fn sew(&mut self, pin: &Pin, rig: &Rig, size: f64) {
        let Self { needle, hem, dark, light } = self;
        let mark = Mark::Sign(pin.kind, rig.finish, rig.small);
        let far = pin.reach() + ROOM;
        let corners = [[-far; 2], [far; 2]];

        hem.carve(mark, size, corners.iter(), |on, view| hem_on(on, needle, pin, rig, view));

        for (stamp, is_lit) in [(dark, false), (light, true)] {
            stamp.carve(mark, size, corners.iter(), |on, view| {
                cover(on, needle, rig, view, is_lit);
            });
        }
    }
}

/// The edge of the dot of a sign, from its right side or from its left one.
fn dot_of(pin: &Pin, side: f64) -> Vec<Point> {
    let around = |[x, y, radius]: [f64; 3]| {
        DIRECTIONS.iter().map(move |[cos, sin]| [x + side * cos * radius, y + sin * radius])
    };

    pin.dot.into_iter().flat_map(around).collect()
}

/// Draws what sticks out of a sign: loose fluff, or the ends of its threads.
fn hem_on(on: &mut Stencil, needle: &mut Needle, pin: &Pin, rig: &Rig, view: &View) {
    let Hem { dashes, stroke } = match rig.finish {
        Finish::Crochet => crochet::HEM,
        Finish::Fuzz => return fluff_on(on, needle, pin, rig.small, view),
        _ => fur::HEM,
    };

    needle.fill(on, stroke.opacity, |lines| {
        for edge in [&pin.outline, &dot_of(pin, -1.0)] {
            lines.dashes(edge, dashes, stroke.width, view);
        }
    });
}

fn fluff_on(on: &mut Stencil, needle: &mut Needle, pin: &Pin, small: bool, view: &View) {
    let Stroke { width, opacity } = hem_stroke(small);
    let view = view.of_part([0.0; 2], TENTH);
    let fibres = [&pin.outline, &dot_of(pin, 1.0)].map(|edge| hem_of(edge, small));

    needle.stroke(on, Stroke { width: width * view.scale, opacity }, |pen| {
        for fibre in fibres.iter().flatten() {
            pen.fibre(fibre.map(|point| view.place(point)));
        }
    });
}

/// Covers a sign with the same threads as a body, only finer.
fn cover(on: &mut Stencil, needle: &mut Needle, rig: &Rig, view: &View, is_lit: bool) {
    let small = rig.small;
    let flat = view.turned([0.0; 2], SAME);

    match (rig.finish, is_lit) {
        (Finish::Crochet, _) => swatch(needle, on, view, is_lit),
        (Finish::Fuzz, true) if small => tangle(needle, on, &flat, lint(), SMALL_LINT, small),
        (Finish::Fuzz, true) => {
            let place = flat.part([0.0; 2], turn_by(LINT_TURN * TAU / 360.0));

            tangle(needle, on, &place, lint(), LINT_SHINE, small);
        }
        (Finish::Fuzz, false) if !small => tangle(needle, on, &flat, lint(), LINT_SHADE, small),
        (Finish::Plush, true) => {
            let place = flat.part([0.0; 2], SAME.map(|share| share * FINE));

            comb(needle, on, [place; 3], small, FINE_SHEEN);
        }
        _ => {}
    }
}
