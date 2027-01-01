use super::{
    cloth::Cloth,
    stencil::Stencil,
    thread::Needle,
    view::{Place as _, Turned, View},
};
use crate::{
    core::matrix::SAME,
    drawing::Drawing,
    render::{
        crochet::{BOLD, FINE, GAP_SHADE, GAPS, HEIGHT, SWATCH, TENTH, TWIST, Take, WIDTH, Weave},
        fabric::Fabric,
        fur::Stroke,
    },
};

/// Knits a body. What is between its strands is in the shade.
pub(super) fn knit(
    cloth: &mut Cloth,
    drawing: &Drawing,
    fabric: &Fabric,
    view: &View,
    pelt: &Turned,
) {
    let Cloth { mask, dark, light, needle, .. } = cloth;
    let Drawing { rig, pose, .. } = drawing;
    let weave = Weave::of(rig, pose, Take::Live);
    let yarn = weave.knit(&weave.rounds(&rig.figure.mold));

    needle.fill(mask, 1.0, |lines| lines.outline(&fabric.edge, view));
    dark.choose(mask.area(), 1.0);
    needle.clear(dark, |lines| {
        for strand in &yarn.strands {
            lines.outline(strand, pelt);
        }
    });

    for twist in TWIST {
        let place = pelt.part([twist.aside, 0.0], SAME);
        let Stroke { width, opacity } = twist.stroke;
        let stroke = Stroke { width: width * TENTH * place.size(), opacity };

        needle.stroke(if twist.is_lit { light } else { dark }, stroke, |pen| {
            for [from, to] in &yarn.fibres {
                pen.line(place.place(*from), place.place(*to));
            }
        });
    }
}

/// How far a flat piece goes from the middle of a sign.
const REACH: f64 = 20.0;

/// Knits a flat piece of the same yarn for a sign: what is in the shade of its
/// stitches, or what is in the light.
pub(super) fn swatch(needle: &mut Needle, on: &mut Stencil, view: &View, is_lit: bool) {
    let [width, height] = [WIDTH, HEIGHT].map(|side| side * FINE);
    let [across, down] = [width, height].map(|side| (REACH / side).ceil() as i32);
    let stitches: Vec<View> = (-down..down)
        .flat_map(|row| (-across..across).map(move |column| [column, row].map(f64::from)))
        .map(|[column, row]| view.of_part([column * width, row * height], FINE))
        .collect();

    if !is_lit {
        let gaps = stitches.iter().flat_map(|stitch| GAPS.map(|gap| (stitch, gap)));

        needle.fill(on, GAP_SHADE, |lines| {
            for (stitch, gap) in gaps {
                lines.sharp(gap.iter().map(|point| stitch.place(*point)));
            }
        });
    }

    for twist in TWIST.iter().filter(|twist| twist.is_lit == is_lit) {
        let Stroke { width, opacity } = twist.stroke;
        let width = width * BOLD * FINE * view.scale;
        let aside = twist.aside / TENTH;
        let lines = stitches
            .iter()
            .flat_map(|stitch| SWATCH.map(|line| line.map(|[x, y]| stitch.place([x + aside, y]))));

        needle.stroke(on, Stroke { width, opacity }, |pen| {
            for [from, to] in lines {
                pen.line(from, to);
            }
        });
    }
}
