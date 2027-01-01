use super::{
    area::Area,
    stencil::{Exact, Stencil, exact, least, most},
    view::{Place as _, Spot, Turned, View},
};
use crate::{
    core::geometry::Point,
    render::{badge::Badge, finishes::Finish},
};

/// How many cells of a stamp there are along each pixel. With two of them it
/// looks as sharp as what is drawn right where it goes.
pub(super) const FINE: f64 = 2.0;
/// Most cells along its sides. In the largest pictures there are fewer of them
/// for each pixel, and nobody can tell.
pub(super) const MOST: f64 = 2048.0;
/// Empty cells around it.
const BORDER: f64 = 2.0;

/// What a stamp looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Tuft,
    Wisp,
    Fluff,
    SmallFluff,
    /// What goes on a sign, and whether it is small.
    Sign(Badge, Finish, bool),
}

/// Something small that is drawn once for each size, and then pressed wherever
/// it goes, however it turns. It is far quicker than drawing it again.
#[derive(Clone, Debug, Default)]
pub(super) struct Stamp {
    /// What it was drawn for, and how large, if it was.
    drawn: Option<(Mark, u64)>,
    view: View,
    shape: Stencil,
}

impl Stamp {
    /// Draws it for what takes some pixels for each unit, unless it is already
    /// there. It has to be as large as some of its points.
    pub(super) fn carve<'a>(
        &mut self,
        mark: Mark,
        size: f64,
        points: impl Iterator<Item = &'a Point>,
        draw: impl FnOnce(&mut Stencil, &View),
    ) {
        let drawn = Some((mark, size.to_bits()));

        if self.drawn == drawn {
            return;
        }

        let [low, high] = points.fold([[f64::MAX; 2], [f64::MIN; 2]], |[low, high], [x, y]| {
            [[low[0].min(*x), low[1].min(*y)], [high[0].max(*x), high[1].max(*y)]]
        });
        let longest = (high[0] - low[0]).max(high[1] - low[1]);
        let scale = (size * FINE).min(MOST / longest);
        let [width, height] =
            [0, 1].map(|axis| ((high[axis] - low[axis]) * scale + BORDER * 2.0) as usize + 1);

        self.drawn = drawn;
        self.view = View { scale, corner: low.map(|axis| BORDER - axis * scale) };
        self.shape.choose(Area::new(width, height), 0.0);
        self.shape.pixel = FINE as f32;
        draw(&mut self.shape, &self.view);
    }

    /// Adds it to a stencil, where its origin goes and turned as that is.
    pub(super) fn press(&self, on: &mut Stencil, place: &Turned, strength: f32) {
        let Area { width, height, .. } = self.shape.area();
        let corners = [[0, 0], [width, 0], [0, height], [width, height]]
            .map(|[x, y]| place.place(self.view.point([x as f64, y as f64])));
        let area = on.area().between(bounds_of(&corners));
        let way = Way::of(&self.view, place);
        let step = exact(way.right);

        for row in area.top..area.top + area.height {
            let start = way.start(area.left, row);
            let [first, last] = way.inside(start, [width, height]);
            let cells = on.cells_of(row, area.left, area.width);
            let last = last.min(cells.len());
            let Some(cells) = cells.get_mut(first..last) else { continue };
            let start = [0, 1].map(|axis| start[axis] + way.right[axis] * first as f32);

            self.press_row(cells, [exact(start), step], strength);
        }
    }

    /// Adds it to some cells, from the place of the first one and by how much it
    /// changes in each.
    fn press_row(&self, cells: &mut [f32], [mut spot, step]: [Exact; 2], strength: f32) {
        for cell in cells {
            // Most of them are on the body, where nothing can be added.
            if *cell < 1.0 {
                *cell += (1.0 - *cell) * self.shape.cover_at(spot) * strength;
            }

            spot = [0, 1].map(|axis| spot[axis].wrapping_add(step[axis]));
        }
    }
}

/// How to go over a stencil as pixels go one after another.
pub(super) struct Way {
    /// How many cells there are to the next pixel of a row, across and down.
    pub(super) right: Spot,
    /// And to the one below.
    down: Spot,
    /// The pixel where its origin goes, and the cell where that is.
    origin: Spot,
    corner: Spot,
}

impl Way {
    pub(super) fn of(view: &View, place: &Turned) -> Self {
        let [a, b, c, d] = place.back().map(|share| share * view.scale as f32);

        Self {
            right: [a, b],
            down: [c, d],
            origin: place.origin,
            corner: view.corner.map(|axis| axis as f32 - 0.5),
        }
    }

    /// The place of the middle of a pixel, from the middle of the first cell.
    pub(super) fn start(&self, column: usize, row: usize) -> Spot {
        let Self { right, down, origin, corner } = self;
        let (x, y) = (column as f32 + 0.5 - origin[0], row as f32 + 0.5 - origin[1]);

        [0, 1].map(|axis| x * right[axis] + y * down[axis] + corner[axis])
    }

    /// The pixels of a row that are on a stencil of some size: the first one,
    /// and the one after the last.
    fn inside(&self, start: Spot, size: [usize; 2]) -> [usize; 2] {
        let [across, along] = [0, 1].map(|axis| {
            // What is not turned never gets to the other side.
            let right = self.right[axis];
            let share = 1.0 / if right == 0.0 { f32::MIN_POSITIVE } else { right };
            let (one, other) =
                (-start[axis] * share, (size[axis] as f32 - 1.0 - start[axis]) * share);

            [least(one, other), most(one, other)]
        });

        [most(across[0], along[0]), least(across[1], along[1])].map(|step| (step + 1.0) as usize)
    }
}

fn bounds_of(spots: &[Spot]) -> [Spot; 2] {
    spots.iter().fold([[f32::MAX; 2], [f32::MIN; 2]], |[low, high], [x, y]| {
        [[least(low[0], *x), least(low[1], *y)], [most(high[0], *x), most(high[1], *y)]]
    })
}
