use super::view::Spot;

/// A rectangle of pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Area {
    pub(super) left: usize,
    pub(super) top: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}

impl Area {
    pub(super) const fn new(width: usize, height: usize) -> Self {
        Self { left: 0, top: 0, width, height }
    }

    /// The pixels between two corners, as far as they are in this area.
    pub(super) fn between(&self, [low, high]: [Spot; 2]) -> Self {
        let limits = [(self.left, self.width), (self.top, self.height)];
        let [(left, width), (top, height)] = [0, 1].map(|axis| {
            let (first, count) = limits[axis];
            let from = (low[axis] as usize).clamp(first, first + count);
            let to = ((high[axis] + 1.0) as usize).clamp(from, first + count);

            (from, to - from)
        });

        Self { left, top, width, height }
    }

    pub(super) const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub(super) fn corners(&self) -> [Spot; 2] {
        let Self { left, top, width, height } = self;

        [[*left as f32, *top as f32], [(left + width) as f32, (top + height) as f32]]
    }

    /// The part of a box that is in this area or close to it, in pixels.
    pub(super) fn near(&self, room: f32, [low, high]: [Spot; 2]) -> [Spot; 2] {
        let [start, end] = self.corners();
        let limit = |axis: usize, place: f32| place.max(start[axis] - room).min(end[axis] + room);

        [low, high].map(|corner| [0, 1].map(|axis| limit(axis, corner[axis])))
    }
}
