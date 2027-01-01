use super::{
    cloth::Cloth,
    plush::sides_of,
    stamp::{Mark, Stamp},
    stencil::Stencil,
    thread::Needle,
    view::{Place as _, Turned, View, turn_by},
};
use crate::{
    core::{
        geometry::{Point, TAU},
        matrix::{SAME, multiply},
    },
    render::{
        fabric::Fabric,
        fur::Stroke,
        fuzz::{Place, SOFT, TENTH, fluff_of, fluff_stroke, fuzz_stroke, patch_of, rings_of},
    },
};

/// Grows fluff on the edge of a body and all over it.
pub(super) fn grow(cloth: &mut Cloth, fabric: &Fabric, view: &View, pelt: &Turned, small: bool) {
    let Cloth { mask, dark, light, needle, tuft, felt, .. } = cloth;

    needle.fill(mask, 1.0, |lines| lines.outline(&fabric.edge, view));

    for Stroke { width, opacity } in SOFT {
        needle.fill(mask, opacity, |lines| lines.ring(&fabric.edge, width, view));
    }

    fringe(tuft, needle, mask, &fabric.edge, view, small);

    if !small {
        felt.weave(needle, view.scale);
        felt.spread(mask, [dark, light], &view.turned(fabric.felt, turn_by(fabric.turn)));
    }

    for (ring, at) in rings_of(small).into_iter().zip(fabric.layers) {
        tangle(needle, light, &pelt.part(at, SAME), ring, fuzz_stroke(small), small);
    }
}

/// Grows loose fibres on an edge.
fn fringe(
    stamp: &mut Stamp,
    needle: &mut Needle,
    mask: &mut Stencil,
    edge: &[Point],
    view: &View,
    small: bool,
) {
    let mark = if small { Mark::SmallFluff } else { Mark::Fluff };
    let fibres = fluff_of(small);
    let stroke = fluff_stroke(small);

    stamp.carve(mark, TENTH * view.scale, fibres.iter().flatten(), |shape, view| {
        needle.stroke(shape, Stroke { width: stroke.width * view.scale, ..stroke }, |pen| {
            for fibre in fibres {
                pen.fibre(fibre.map(|point| view.place(point)));
            }
        });
    });

    for place in sides_of(edge, TENTH, view) {
        stamp.press(mask, &place, 1.0);
    }
}

/// Covers something with patches of fluff.
pub(super) fn tangle(
    needle: &mut Needle,
    on: &mut Stencil,
    place: &Turned,
    patches: impl IntoIterator<Item = Place>,
    stroke: Stroke,
    small: bool,
) {
    for Place { around, far, scale: [along, across], spin } in patches {
        let degrees = |angle: f64| turn_by(angle * TAU / 360.0);
        let place = place
            .part([0.0; 2], degrees(around))
            .part([far, 0.0], multiply([along, 0.0, 0.0, across], degrees(spin)));

        lay(needle, on, &place, stroke, small);
    }
}

/// Lays a patch of fibres in its place.
pub(super) fn lay(
    needle: &mut Needle,
    on: &mut Stencil,
    place: &Turned,
    stroke: Stroke,
    small: bool,
) {
    needle.stroke(on, Stroke { width: stroke.width * place.size(), ..stroke }, |pen| {
        for fibre in patch_of(small) {
            pen.curve(fibre.map(|point| place.place(point)));
        }
    });
}
