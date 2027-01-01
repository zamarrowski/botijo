use std::{array, fmt};

use super::{
    area::Area,
    canvas::Ink,
    contours::Contours,
    grid::{Field, Grid, REACH, Reader},
    scene::Sitter,
    stencil::Stencil,
    tint::{CLEAR, Gradient, Tint, faded, gap_in, over, tint},
    view::{Place, Spot, View},
};
use crate::{
    core::color::Rgb,
    drawing::glow_of,
    render::{finishes::Finish, tones::Tones},
};

/// How far along its way the light is at each place of a picture. It goes from
/// (24, 12), at 0, to (76, 102), at 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sun {
    start: f32,
    slope: Spot,
}

impl Sun {
    pub(super) fn of(view: &View) -> Self {
        let View { scale, corner: [x, y] } = view;
        let [across, down] = [52.0, 90.0].map(|slope| slope / (10_804.0 * scale));
        let start = -x * across - y * down - 2328.0 / 10_804.0;

        Self { start: start as f32, slope: [across as f32, down as f32] }
    }

    pub(super) fn at(&self, x: f32, y: f32) -> f32 {
        self.start + x * self.slope[0] + y * self.slope[1]
    }
}

/// How strong a light is along its way. There is some where it starts, which is
/// below zero here, and some of another colour where it ends.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fall {
    start: f32,
    /// Where the first one is over.
    over: f32,
    /// Where the other one starts, and where it is full.
    end: [f32; 2],
}

/// The side that faces the light, and the shadow on the other one.
pub(super) const RIM: Fall = Fall { start: 0.85, over: 0.36, end: [0.42, 0.9] };
/// The edge, which has light of its own in the shadow.
const EDGE: Fall = Fall { start: 1.0, over: 0.33, end: [0.5, 0.9] };

impl Fall {
    pub(super) fn with(&self, opacity: f32) -> impl Fn(f32) -> f32 + use<> {
        let Self { start, over, end: [from, full] } = *self;
        let (near, far) = (opacity * start / over, opacity / (full - from));

        move |way| (way - from).clamp(0.0, full - from) * far - (over - way).clamp(0.0, over) * near
    }
}

/// A line of light along the edge of a body.
#[derive(Clone, Copy, Debug)]
struct Glaze {
    width: f64,
    /// How much it is out of focus.
    blur: f64,
    opacity: f64,
    fall: Fall,
}

/// The one that makes a body look round, and a thin one.
fn glazes_of(finish: Finish, small: bool) -> [Glaze; 2] {
    let recipe = finish.recipe();

    if small {
        return [
            Glaze { width: 11.0, blur: 0.0, opacity: recipe.rim * 0.6, fall: RIM },
            Glaze { width: 5.0, blur: 0.0, opacity: recipe.edge * 0.7, fall: EDGE },
        ];
    }

    [
        Glaze { width: 17.0, blur: 4.4, opacity: recipe.rim, fall: RIM },
        Glaze { width: 5.0, blur: 1.5, opacity: recipe.edge, fall: EDGE },
    ]
}

/// Cells that fit in what a blur mixes. With more of them it looks the same.
const FINE: f32 = 2.0;

/// What it takes to draw them.
#[derive(Clone, Default)]
struct Tools {
    contours: Contours,
    stencil: Stencil,
    spare: Vec<f32>,
}

impl Glaze {
    /// Draws how strong it is in each place of an area.
    fn draw(&self, field: &mut Field<1>, sitter: &Sitter, area: Area, tools: &mut Tools) {
        let Tools { contours, stencil, spare } = tools;
        let Sitter { body, view, .. } = sitter;
        let blur = (self.blur * view.scale) as f32;
        let sun = Sun::of(view);
        let strength = self.fall.with(self.opacity as f32);

        contours.clear();
        contours.ring(&body.outline, self.width, view);

        let grid = Grid::over(area.near(blur * REACH, contours.bounds()), (blur / FINE).max(1.0));

        contours.change(|spot| grid.cell(spot));
        field.start(grid);
        field.cover(contours, stencil, |x, y| strength(sun.at(x, y)));

        if blur > 0.0 {
            field.blur(blur, spare);
        }
    }
}

/// The colours of a body before any light falls on it, around the place that
/// faces the light.
pub(super) struct Skin {
    middle: Spot,
    share: f32,
    gradient: Gradient<3>,
}

impl Skin {
    pub(super) fn of(finish: Finish, tones: &Tones, view: &View) -> Self {
        let Tones { lit, base, deep, .. } = *tones;
        let [near, middle, far] = finish.recipe().body;

        Self {
            middle: view.place([34.0, 24.0]),
            share: (1.0 / (72.0 * view.scale)) as f32,
            gradient: Gradient::new([(0.0, lit, near), (0.5, base, middle), (1.0, deep, far)]),
        }
    }

    pub(super) fn at(&self, x: f32, y: f32) -> Tint {
        let (right, down) = (x - self.middle[0], y - self.middle[1]);

        self.gradient.at((right * right + down * down).sqrt() * self.share)
    }

    /// Its colour, if it has only one.
    pub(super) fn plain(&self) -> Option<Tint> {
        self.gradient.is_plain().then(|| self.gradient.at(0.0))
    }

    /// Works out the colour of each cell of a field.
    pub(super) fn spread(&self, field: &mut Field<4>) {
        let grid = field.grid;

        for (y, cells) in grid.rows().zip(field.cells.chunks_exact_mut(grid.width)) {
            for (x, cell) in grid.columns().zip(cells) {
                *cell = self.at(x, y);
            }
        }
    }
}

/// What lights a body up from the inside.
pub(super) struct Lamp {
    middle: Spot,
    share: f32,
    glow: Tint,
}

impl Lamp {
    pub(super) fn of(sitter: &Sitter) -> Self {
        let Sitter { drawing, view, .. } = sitter;

        Self {
            middle: view.place([50.0, 52.0]),
            share: (1.0 / (46.0 * view.scale)) as f32,
            glow: tint(drawing.rig.tones.rim, 0.9 * glow_of(&drawing.pose) as f32),
        }
    }

    pub(super) fn is_on(&self) -> bool {
        self.glow[3] > 0.0
    }

    pub(super) fn glow(&self, x: f32, y: f32) -> Tint {
        if !self.is_on() {
            return CLEAR;
        }

        let (right, down) = (x - self.middle[0], y - self.middle[1]);

        faded(self.glow, (1.0 - (right * right + down * down).sqrt() * self.share).max(0.0))
    }
}

/// A band of light that crosses a polished body from side to side.
struct Gleam(Sun);

impl Gleam {
    fn of(sitter: &Sitter) -> Option<Self> {
        let Sitter { drawing, view, .. } = sitter;
        let way = drawing.moment.gleam;
        let [across, down] = [32.0, 8.0].map(|slope| slope / (1088.0 * view.scale));
        let [x, y] = view.corner;
        // It starts 53.8 to the left of the canvas and goes on for 184.
        let start = ((53.8 - way * 184.0) * 32.0 - 45.0 * 8.0) / 1088.0;
        let is_there = way > 0.0 && way < 1.0 && drawing.rig.finish.recipe().polish > 0.0;

        let band = Sun {
            start: (start - x * across - y * down) as f32,
            slope: [across as f32, down as f32],
        };

        is_there.then_some(Self(band))
    }

    fn at(&self, x: f32, y: f32) -> Tint {
        tint(Rgb::WHITE, (1.0 - (self.0.at(x, y) * 2.0 - 1.0).abs()).max(0.0) * 0.55)
    }
}

/// A light of one colour below zero, and of another one above.
fn sided([near, far]: [Tint; 2], strength: f32) -> Tint {
    faded(if strength < 0.0 { near } else { far }, strength.abs())
}

/// The light on a body, worked out for cells that are larger than pixels. All
/// of it is so soft that nobody can tell.
#[derive(Clone, Default)]
pub(super) struct Lights {
    rim: Field<1>,
    edge: Field<1>,
    /// The body with its soft light.
    soft: Field<4>,
    /// How much of the body can be seen through that light.
    gap: Field<1>,
    tools: Tools,
}

impl fmt::Debug for Lights {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lights").field("soft", &self.soft).finish_non_exhaustive()
    }
}

impl Lights {
    /// What to paint a body with, in an area of the picture.
    pub(super) fn on(&mut self, sitter: &Sitter, area: Area) -> Wash<'_> {
        let rig = &sitter.drawing.rig;
        let [rim, edge] = glazes_of(rig.finish, rig.small);
        let skin = Skin::of(rig.finish, &rig.tones, &sitter.view);

        rim.draw(&mut self.rim, sitter, area, &mut self.tools);
        edge.draw(&mut self.edge, sitter, area, &mut self.tools);
        self.mix(sitter, &skin);

        let columns = (area.left..area.left + area.width).map(|column| column as f32 + 0.5);

        Wash {
            left: area.left,
            soft: self.soft.reader(columns.clone()),
            gap: self.gap.reader(columns.clone()),
            edge: self.edge.reader(columns),
            edges: [tint(rig.tones.rim, 1.0), tint(rig.tones.glow, 1.0)],
            gleam: Gleam::of(sitter),
            skin,
        }
    }

    fn mix(&mut self, sitter: &Sitter, skin: &Skin) {
        let Self { rim, soft, gap, .. } = self;
        let Tones { rim: near, dark, .. } = sitter.drawing.rig.tones;
        let rims = [tint(near, 1.0), tint(dark, 1.0)];
        let lamp = Lamp::of(sitter);
        let grid = rim.grid;

        soft.start(grid);
        gap.start(grid);

        let soft = soft.cells.chunks_exact_mut(grid.width);
        let cells = soft.zip(gap.cells.chunks_exact_mut(grid.width));

        for ((y, rim), (soft, gap)) in
            grid.rows().zip(rim.cells.chunks_exact(grid.width)).zip(cells)
        {
            for (((x, [rim]), soft), gap) in grid.columns().zip(rim).zip(soft).zip(gap) {
                let light = over(sided(rims, *rim), lamp.glow(x, y));

                *soft = over(light, skin.at(x, y));
                *gap = [gap_in(light)];
            }
        }
    }
}

/// The colours of a body under the light.
pub(super) struct Wash<'a> {
    left: usize,
    soft: Reader<'a, 4>,
    gap: Reader<'a, 1>,
    edge: Reader<'a, 1>,
    edges: [Tint; 2],
    gleam: Option<Gleam>,
    skin: Skin,
}

/// More than this is a whole pixel.
const WHOLE: f32 = 0.999;

impl Ink for Wash<'_> {
    fn fill(&mut self, [column, row]: [usize; 2], covers: &[f32], colors: &mut [Tint]) {
        let (x, y) = (column as f32 + 0.5, row as f32 + 0.5);
        let (from, count) = (column - self.left, covers.len());

        self.soft.go(y);
        self.edge.go(y);
        self.gap.go(y);

        let (soft, edge) = (self.soft.read(from, count), self.edge.read(from, count));

        for ((color, soft), [edge]) in colors.iter_mut().zip(soft).zip(edge) {
            *color = over(sided(self.edges, *edge), *soft);
        }

        if let Some(gleam) = &self.gleam {
            for (index, color) in colors.iter_mut().enumerate() {
                *color = over(gleam.at(x + index as f32, y), *color);
            }
        }

        for (color, cover) in colors.iter_mut().zip(covers) {
            *color = faded(*color, *cover);
        }

        // Programs that draw SVGs cut the light apart from the body, so along
        // the edge a bit more of the body can be seen under it.
        for (index, (color, cover)) in colors.iter_mut().zip(covers).enumerate() {
            if *cover < WHOLE {
                let x = x + index as f32;
                let gleam = self.gleam.as_ref().map_or(1.0, |gleam| gap_in(gleam.at(x, y)));
                let hidden =
                    1.0 - gleam * self.gap.at(from + index)[0] * (1.0 - edge[index][0].abs());
                let skin = self.skin.at(x, y);
                let more = hidden * cover * (1.0 - cover);

                *color = array::from_fn(|channel| color[channel] + skin[channel] * more);
            }
        }
    }
}
