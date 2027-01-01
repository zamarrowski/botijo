use super::{
    geometry::{Point, lerp, sign},
    sculpt::{DIRECTIONS, RAYS},
};

/// Samples a full turn, interpolating across the join as well.
pub(crate) fn resample(radii: &[f64]) -> Option<[f64; RAYS]> {
    if !radii.iter().all(|radius| radius.is_finite() && *radius > 0.0) {
        return None;
    }

    let longest = radii.iter().copied().fold(0.0, f64::max);

    (longest > 0.0).then(|| {
        std::array::from_fn(|ray| {
            let at = (ray * radii.len()) as f64 / RAYS as f64;
            let index = at.floor() as usize;
            let next = (index + 1) % radii.len();

            lerp(radii[index] / longest, radii[next] / longest, at - index as f64)
        })
    })
}

/// The centre of area stays put when an edge is split into smaller ones.
fn centroid(points: &[Point]) -> (Point, f64) {
    let [mut x, mut y, mut area] = [0.0; 3];
    let [mut a, mut b] = points[points.len() - 1];

    for [c, d] in points.iter().copied() {
        let cross = a * d - b * c;

        x += (a + c) * cross;
        y += (b + d) * cross;
        area += cross;
        [a, b] = [c, d];
    }

    ([x / (3.0 * area), y / (3.0 * area)], area)
}

/// The inner side of an edge of the logo.
#[derive(Clone, Copy)]
struct HalfPlane {
    from: Point,
    to: Point,
    winding: f64,
}

impl HalfPlane {
    fn side(&self, [u, v]: Point) -> f64 {
        let ([x, y], [a, b]) = (self.from, self.to);

        self.winding * ((a - x) * (v - y) - (b - y) * (u - x))
    }

    /// Clips a convex region to this side.
    fn clip(&self, region: &[Point]) -> Vec<Point> {
        let mut inside = Vec::with_capacity(region.len() + 1);
        let mut last = region[region.len() - 1];
        let mut before = self.side(last);

        for point in region.iter().copied() {
            let after = self.side(point);

            if before * after < 0.0 {
                let t = before / (before - after);

                inside.push([lerp(last[0], point[0], t), lerp(last[1], point[1], t)]);
            }
            if after >= 0.0 {
                inside.push(point);
            }

            last = point;
            before = after;
        }

        inside
    }
}

/// From the kernel of a polygon every edge is visible. The centroid usually
/// works, but for a thin L it can even fall outside the logo. In that case
/// intersect the inner half-planes to find the elbow. Overhangs can leave no
/// such region, so keep the centroid for the outermost crossings.
fn origin_of(polygon: &[Point]) -> Option<Point> {
    let (middle, area) = centroid(polygon);

    if area == 0.0 || area.is_nan() {
        return None;
    }

    let winding = sign(area);
    let mut sides: Vec<HalfPlane> = polygon
        .iter()
        .enumerate()
        .map(|(index, from)| HalfPlane {
            from: *from,
            to: polygon[(index + 1) % polygon.len()],
            winding,
        })
        .collect();
    let mut origin = middle;
    let mut region = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    // Only cut along edges we cannot see yet. This avoids clipping against
    // thousands of tiny segments when a logo has just one notch.
    while !sides.is_empty() {
        let (visible, hidden): (Vec<HalfPlane>, Vec<_>) =
            sides.into_iter().partition(|side| side.side(origin) >= 0.0);

        if hidden.is_empty() {
            break;
        }

        for side in hidden {
            region = side.clip(&region);

            if region.len() < 3 {
                return Some(middle);
            }
        }

        let (inside, size) = centroid(&region);

        if size.is_nan() || size <= f64::EPSILON {
            return Some(middle);
        }

        origin = inside;
        sides = visible;
    }

    Some(origin)
}

/// Cross the ray with each edge. Count a vertex on only one side of the line,
/// so a ray through a corner works in either winding order. A body has just
/// one radius per direction, so keep the outermost crossing.
fn reach(edge: &[Point], [cos, sin]: Point) -> f64 {
    let [mut a, mut b] = edge[edge.len() - 1];
    let mut before = cos * b - sin * a;
    let mut far = 0.0_f64;

    for [x, y] in edge.iter().copied() {
        let after = cos * y - sin * x;

        if (before > 0.0) != (after > 0.0) {
            far = far.max((a * y - b * x) / (after - before));
        }

        [a, b] = [x, y];
        before = after;
    }

    far
}

/// Closes the polygon and measures it in the same directions as a sculpted body.
pub(crate) fn trace_contour(points: &[Point], center: Option<Point>) -> Option<[f64; RAYS]> {
    if points.len() < 3 || !points.iter().flatten().all(|value| value.is_finite()) {
        return None;
    }

    // Work near zero, at unit scale, before multiplying coordinates.
    let [mut left, mut top] = points[0];
    let [mut right, mut bottom] = points[0];

    for [x, y] in points.iter().copied() {
        left = left.min(x);
        top = top.min(y);
        right = right.max(x);
        bottom = bottom.max(y);
    }

    let scale = (right - left).max(bottom - top);

    if scale == 0.0 || !scale.is_finite() {
        return None;
    }

    let local = |[x, y]: Point| [(x - left) / scale, (y - top) / scale];
    let polygon: Vec<Point> = points.iter().copied().map(local).collect();
    let [cx, cy] = center.map_or_else(|| origin_of(&polygon), |center| Some(local(center)))?;
    let edge: Vec<Point> = polygon.iter().map(|[x, y]| [x - cx, y - cy]).collect();

    Some(DIRECTIONS.map(|direction| reach(&edge, direction)))
}
