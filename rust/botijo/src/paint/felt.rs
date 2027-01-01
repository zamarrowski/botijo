use super::{
    area::Area,
    fuzz::lay,
    stamp::{FINE, MOST, Way},
    stencil::{Exact, Stencil, exact},
    thread::Needle,
    view::{Spot, Turned, View, turn_by},
};
use crate::{
    core::geometry::TAU,
    render::fuzz::{FELT_SHADE, FELT_SHINE, TENTH, TILE},
};

/// A square of felt has this many cells along each side at least.
const LEAST: f64 = 4.0;

/// What is under the fluff of a body: a square of dark fibres with others in
/// the light on top, which joins itself on all sides. It is drawn once for
/// each size, and then it covers anything.
#[derive(Clone, Debug, Default)]
pub(super) struct Felt {
    /// Pixels for each unit when it was drawn.
    scale: f64,
    /// Cells along each side before it starts again.
    side: usize,
    dark: Stencil,
    light: Stencil,
}

impl Felt {
    /// Draws it for a size, unless it already is.
    pub(super) fn weave(&mut self, needle: &mut Needle, scale: f64) {
        if self.scale.to_bits() == scale.to_bits() {
            return;
        }

        self.scale = scale;
        self.side = (TILE * scale * FINE).clamp(LEAST, MOST).ceil() as usize;

        // One more, for what is between the last cell and the first one.
        let area = Area::new(self.side + 1, self.side + 1);
        let view = self.view();

        for (on, stroke, turn) in
            [(&mut self.dark, FELT_SHADE, 0.0), (&mut self.light, FELT_SHINE, TAU / 4.0)]
        {
            let matrix = turn_by(turn).map(|share| share * TENTH);

            on.choose(area, 0.0);
            on.pixel = FINE as f32;

            // Fibres come from the squares around it too.
            for (column, row) in (0..9).map(|index| (index % 3 - 1, index / 3 - 1)) {
                let middle = [column, row].map(|square| (f64::from(square) + 0.5) * TILE);

                lay(needle, on, &view.turned(middle, matrix), stroke, false);
            }
        }
    }

    fn view(&self) -> View {
        View { scale: self.side as f64 / TILE, corner: [0.0; 2] }
    }

    /// Covers what is left to see of a body: in the shade, and in the light.
    pub(super) fn spread(&self, mask: &Stencil, planes: [&mut Stencil; 2], place: &Turned) {
        let Area { left, top, width, height } = mask.area();
        let way = Way::of(&self.view(), place);
        let side = self.side as f32;
        let around = |spot: Spot| exact(spot.map(|axis| axis.rem_euclid(side)));
        let step = around(way.right);

        for (from, plane) in [&self.dark, &self.light].into_iter().zip(planes) {
            for row in top..top + height {
                let covers = mask.part(row, left, width);
                let cells = plane.cells_of(row, left, width);

                spread_row(from, cells, covers, [around(way.start(left, row)), step]);
            }
        }
    }
}

/// Covers some cells with a square that joins itself, from the place of the first
/// one and by how much it changes in each.
fn spread_row(from: &Stencil, cells: &mut [f32], covers: &[f32], [mut spot, step]: [Exact; 2]) {
    // The last cell of the square is the first one again.
    let [limit, _] = exact([from.area().width as f32 - 1.0; 2]);

    for (cell, cover) in cells.iter_mut().zip(covers) {
        if *cover > 0.0 {
            *cell = from.cover_at(spot);
        }

        spot = [0, 1].map(|axis| {
            let next = spot[axis] + step[axis];

            if next >= limit { next - limit } else { next }
        });
    }
}
