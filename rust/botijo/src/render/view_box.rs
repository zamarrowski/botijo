use crate::core::geometry::round;

const BOX: f64 = 100.0;

/// The smallest square with the usual box in it where everything fits. Takes
/// the coordinates one after another, as a path does.
pub(crate) fn box_for(coordinates: impl IntoIterator<Item = f64>, margin: f64) -> [f64; 4] {
    let mut low = [0.0_f64; 2];
    let mut high = [BOX; 2];

    for (index, at) in coordinates.into_iter().enumerate() {
        let axis = index % 2;

        low[axis] = low[axis].min(at - margin);
        high[axis] = high[axis].max(at + margin);
    }

    let side = (high[0] - low[0]).max(high[1] - low[1]).ceil();
    let [x, y] = [0, 1].map(|axis| round((low[axis] + high[axis] - side) / 2.0));

    [x, y, side, side]
}
