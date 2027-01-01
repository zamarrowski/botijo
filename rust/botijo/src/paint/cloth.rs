use std::fmt;

use super::{
    area::Area,
    canvas::{Canvas, Ink},
    felt::Felt,
    grid::{Field, Grid, Reader},
    light::{Lamp, RIM, Skin, Sun},
    scene::Sitter,
    stamp::Stamp,
    stencil::Stencil,
    thread::Needle,
    tint::{Tint, faded, mix, over, tint},
    view::{Place, Spot, View},
};
use crate::{
    core::geometry::Point,
    render::{
        fabric::{Folds, folds_of},
        finishes::Finish,
        fur::Stroke,
        fuzz::HALO,
        tones::Tones,
    },
};

/// A fabric on its way to a picture. All of its parts take the same pixels.
#[derive(Clone, Default)]
pub(super) struct Cloth {
    /// What is left to see of it.
    pub(super) mask: Stencil,
    /// Threads in the shade, and others in the light on top of them.
    pub(super) dark: Stencil,
    pub(super) light: Stencil,
    /// How many of the strokes that add up to a soft shadow are in each place.
    folds: Stencil,
    /// Some light all around.
    halo: Stencil,
    dye: Field<4>,
    pub(super) needle: Needle,
    /// What grows on its edge, short and long.
    pub(super) tuft: Stamp,
    pub(super) wisp: Stamp,
    pub(super) felt: Felt,
}

impl fmt::Debug for Cloth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cloth").field("mask", &self.mask).finish_non_exhaustive()
    }
}

/// Pixels from a colour of the dye to the next one. It changes so little that
/// what is in between can be mixed.
const DYE_STEP: f32 = 4.0;

impl Cloth {
    /// Starts a new one, with nothing on it.
    pub(super) fn start(&mut self, area: Area) {
        for part in [&mut self.mask, &mut self.dark, &mut self.light] {
            part.choose(area, 0.0);
        }
    }

    /// Makes it look round, with light and shade along its edge.
    pub(super) fn fold(&mut self, edge: &[Point], finish: Finish, small: bool, view: &View) {
        let Self { mask, folds, halo, needle, .. } = self;

        folds.choose(mask.area(), 0.0);

        for width in folds_of(finish, small).widths {
            needle.pile(folds, |lines| lines.ring(edge, *width, view));
        }

        if finish == Finish::Fuzz {
            halo.choose(mask.area(), 0.0);

            for Stroke { width, opacity } in HALO {
                needle.fill(halo, opacity, |lines| lines.ring(edge, width, view));
            }
        }
    }

    /// Puts it on a bot, with a dye and with threads of some colours.
    pub(super) fn paint(
        &mut self,
        canvas: &mut Canvas,
        sitter: &Sitter,
        tones: &Tones,
        [dark, light]: [Tint; 2],
    ) {
        let rig = &sitter.drawing.rig;
        let area = self.mask.area();
        let skin = Skin::of(rig.finish, tones, &sitter.view);

        self.dye.start(Grid::over(area.corners(), DYE_STEP));
        skin.spread(&mut self.dye);

        let columns = (area.left..area.left + area.width).map(|column| column as f32 + 0.5);

        let mut dress = Dress {
            left: area.left,
            dye: self.dye.reader(columns),
            threads: [(&self.dark, dark), (&self.light, light)],
            lamp: Lamp::of(sitter),
            sun: Sun::of(&sitter.view),
            folds: &self.folds,
            depth: folds_of(rig.finish, rig.small),
            sides: [tint(rig.tones.rim, 1.0), tint(rig.tones.dark, 1.0)],
            halo: (rig.finish == Finish::Fuzz).then_some(&self.halo),
        };

        canvas.paint_through(&self.mask, &mut dress);
    }
}

/// The colours of a body made of fabric.
struct Dress<'a> {
    left: usize,
    dye: Reader<'a, 4>,
    threads: [(&'a Stencil, Tint); 2],
    lamp: Lamp,
    sun: Sun,
    folds: &'a Stencil,
    depth: Folds,
    /// What faces the light, and what does not.
    sides: [Tint; 2],
    halo: Option<&'a Stencil>,
}

/// How much is hidden by that many layers, one on top of the other, that hide
/// a bit each. It is exact for up to four of them.
fn piled(layers: f32, each: f32) -> f32 {
    let third = 1.0 - (layers - 3.0) * each * (1.0 / 4.0);
    let second = 1.0 - (layers - 2.0) * each * (1.0 / 3.0) * third;
    let first = 1.0 - (layers - 1.0) * each * (1.0 / 2.0) * second;

    layers * each * first
}

impl Ink for Dress<'_> {
    fn fill(&mut self, [column, row]: [usize; 2], covers: &[f32], colors: &mut [Tint]) {
        let (x, y) = (column as f32 + 0.5, row as f32 + 0.5);
        let count = covers.len();

        self.dye.go(y);

        let dye = self.dye.read(column - self.left, count);
        let [(dark, shade), (light, shine)] = self.threads;
        let threads = dark.part(row, column, count).iter().zip(light.part(row, column, count));

        for ((color, dye), (dark, light)) in colors.iter_mut().zip(dye).zip(threads) {
            *color = mix(mix(*dye, shade, *dark), shine, *light);
        }

        if self.lamp.is_on() {
            for (index, color) in colors.iter_mut().enumerate() {
                *color = over(self.lamp.glow(x + index as f32, y), *color);
            }
        }

        let strength = RIM.with(self.depth.opacity as f32);
        let folds = self.folds.part(row, column, count);

        for (index, (color, folds)) in colors.iter_mut().zip(folds).enumerate() {
            let light = strength(self.sun.at(x + index as f32, y));
            let side = self.sides[usize::from(light > 0.0)];

            *color = mix(*color, side, piled(*folds, light.abs()));
        }

        if let Some(halo) = self.halo {
            for (color, halo) in colors.iter_mut().zip(halo.part(row, column, count)) {
                *color = mix(*color, self.sides[0], *halo);
            }
        }

        for (color, cover) in colors.iter_mut().zip(covers) {
            *color = faded(*color, *cover);
        }
    }
}

/// The pixels around an edge, with some room for what sticks out of it.
pub(super) fn area_around(edge: &[Point], room: f64, view: &View, within: Area) -> Area {
    let corners = edge.iter().map(|point| view.place(*point)).fold(
        [[f32::MAX; 2], [f32::MIN; 2]],
        |[low, high]: [Spot; 2], [x, y]| {
            [[low[0].min(x), low[1].min(y)], [high[0].max(x), high[1].max(y)]]
        },
    );
    let room = (room * view.scale) as f32;

    within.between([corners[0].map(|axis| axis - room), corners[1].map(|axis| axis + room)])
}
