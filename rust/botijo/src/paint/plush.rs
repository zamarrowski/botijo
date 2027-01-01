use super::{
    cloth::Cloth,
    scene::Sitter,
    stamp::{Mark, Stamp},
    stencil::Stencil,
    thread::{Needle, Pen},
    view::{Place, Turned, View, turn_by},
};
use crate::{
    core::{
        geometry::{Point, TAU, middle_of},
        matrix::SAME,
    },
    drawing::Drawing,
    render::{
        fabric::Fabric,
        fur::{SHEEN, Stroke, Tuft, WISP, coat_of, patches_of, tuft_of},
    },
};

/// Grows hair on the edge of a body and all over it.
pub(super) fn grow(cloth: &mut Cloth, sitter: &Sitter, fabric: &Fabric, pelt: &Turned) {
    let Sitter { drawing: Drawing { rig, moment, .. }, view, .. } = sitter;
    let Cloth { mask, light, needle, tuft, wisp, .. } = cloth;

    needle.fill(mask, 1.0, |lines| lines.outline(&fabric.edge, view));

    let mut plant = |stamp: &mut Stamp, mark: Mark, tuft: &Tuft, view: &View| {
        stamp.carve(mark, tuft.scale * view.scale, tuft.outline.iter(), |shape, view| {
            needle.fill(shape, 1.0, |lines| {
                lines.sharp(tuft.outline.iter().map(|point| view.place(*point)));
            });
        });

        for place in sides_of(&fabric.edge, tuft.scale, view) {
            stamp.press(mask, &place, tuft.opacity as f32);
        }
    };

    plant(tuft, Mark::Tuft, &tuft_of(rig.small), view);

    if !rig.small {
        plant(wisp, Mark::Wisp, &WISP, &view.of_part(moment.lag, 1.0));
    }

    let layers = fabric.layers.map(|at| pelt.part(at, SAME));

    comb(needle, light, layers, rig.small, SHEEN);
}

/// The middle of each side of an edge, turned as that side goes.
pub(super) fn sides_of(edge: &[Point], scale: f64, view: &View) -> impl Iterator<Item = Turned> {
    edge.iter().enumerate().map(move |(index, from)| {
        let to = edge[(index + 1) % edge.len()];
        let [right, down] = [to[0] - from[0], to[1] - from[1]];
        let share = scale / right.hypot(down).max(f64::MIN_POSITIVE);
        let [cos, sin] = [right * share, down * share];

        view.turned(middle_of(*from, to), [cos, sin, -sin, cos])
    })
}

/// Covers something with hair, in layers that go each one to its own place.
pub(super) fn comb(
    needle: &mut Needle,
    light: &mut Stencil,
    layers: [Turned; 3],
    small: bool,
    opacity: f64,
) {
    for (patch, place) in patches_of(small).iter().zip(layers) {
        for turn in &patch.turns {
            let place =
                place.part([0.0; 2], turn_by(turn * TAU / 360.0).map(|share| share * patch.scale));
            let width = patch.thick * place.size();

            needle.stroke(light, Stroke { width, opacity }, |pen| hairs(pen, &place, small));
        }
    }
}

fn hairs(pen: &mut Pen, place: &Turned, small: bool) {
    for lock in coat_of(small) {
        pen.lines(lock.iter().map(|point| place.place(*point)));
    }
}
