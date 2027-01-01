use super::geometry::Point;

/// `[a, b, c, d]` takes `[x, y]` to `[a x + c y, b x + d y]`.
pub(crate) type Matrix = [f64; 4];

pub(crate) const SAME: Matrix = [1.0, 0.0, 0.0, 1.0];
pub(crate) const ORIGIN: Point = [0.0, 0.0];

/// How many times bigger it makes things.
pub(crate) fn size_of([a, b, c, d]: Matrix) -> f64 {
    a * d - b * c
}

/// What undoes a matrix. Nothing brings back what has lost its size.
pub(crate) fn inverse(matrix: Matrix) -> Matrix {
    let [a, b, c, d] = matrix;
    let size = size_of(matrix);

    if size == 0.0 { [0.0; 4] } else { [d / size, -b / size, -c / size, a / size] }
}

/// Does the second one first, as matrices do.
pub(crate) fn multiply([a, b, c, d]: Matrix, [e, f, g, h]: Matrix) -> Matrix {
    [a * e + c * f, b * e + d * f, a * g + c * h, b * g + d * h]
}

pub(crate) fn middle_of(outline: &[Point]) -> Point {
    let count = outline.len() as f64;
    let [x, y] = outline.iter().fold(ORIGIN, |[x, y], point| [x + point[0], y + point[1]]);

    [x / count, y / count]
}

/// Takes an outline from its middle through a matrix.
pub(crate) fn carry([a, b, c, d]: Matrix, outline: &[Point], middle: Point) -> Vec<Point> {
    outline
        .iter()
        .map(|point| {
            let x = point[0] - middle[0];
            let y = point[1] - middle[1];

            [a * x + c * y, b * x + d * y]
        })
        .collect()
}

/// Sums each point of a shape times the same one of an outline.
fn product_of(shape: &[Point], outline: &[Point], middle: Point) -> Matrix {
    shape.iter().zip(outline).fold([0.0; 4], |[a, b, c, d], ([x, y], [to_x, to_y])| {
        let right = to_x - middle[0];
        let down = to_y - middle[1];

        [a + right * x, b + down * x, c + right * y, d + down * y]
    })
}

pub(crate) fn spread_of(outline: &[Point], middle: Point) -> Matrix {
    product_of(outline, outline, middle)
}

/// The matrix that leaves a shape as close as it gets to an outline, by least
/// squares. Needs the spread of the shape.
pub(crate) fn fit_of(shape: &[Point], spread: Matrix, outline: &[Point], middle: Point) -> Matrix {
    multiply(product_of(shape, outline, middle), inverse(spread))
}
