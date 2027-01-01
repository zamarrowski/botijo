use super::{
    canvas::Canvas,
    cloth::{Cloth, area_around},
    crochet, fuzz, plush,
    scene::Sitter,
    tint::tint,
    view::turn_by,
};
use crate::{
    core::matrix::multiply,
    drawing::Drawing,
    render::{
        crochet::Take,
        fabric::Fabric,
        finishes::Finish,
        fur::{FLUFF, SWING, skin_of},
    },
};

/// Paints a body made of fabric.
pub(super) fn paint_fabric(canvas: &mut Canvas, sitter: &Sitter, cloth: &mut Cloth) {
    let Sitter { drawing: Drawing { rig, pose, .. }, body, view, .. } = sitter;
    let fabric = Fabric::of(rig, body, pose, Take::Live);
    let [across, down] = fabric.stretch;
    let pelt = view.turned(fabric.middle, multiply([across, 0.0, 0.0, down], turn_by(fabric.turn)));

    cloth.start(area_around(&fabric.edge, FLUFF + SWING, view, canvas.area()));

    match rig.finish {
        Finish::Crochet => crochet::knit(cloth, sitter.drawing, &fabric, view, &pelt),
        Finish::Fuzz => fuzz::grow(cloth, &fabric, view, &pelt, rig.small),
        _ => plush::grow(cloth, sitter, &fabric, &pelt),
    }

    cloth.fold(&fabric.edge, rig.finish, rig.small, view);

    let (dye, light) = match rig.finish {
        Finish::Plush => (skin_of(&rig.tones), rig.tones.lit),
        _ => (rig.tones, rig.tones.rim),
    };

    cloth.paint(canvas, sitter, &dye, [rig.tones.dark, light].map(|color| tint(color, 1.0)));
}
