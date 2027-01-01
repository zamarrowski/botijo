use crate::motion::life::ease;

/// Makes a film end where it begins: its first frames come little by little
/// from the ones that would follow the last one.
pub(super) fn close_loop<T>(frames: &mut [T], tail: &[T], mix: impl Fn(&T, &T, f64) -> T) {
    let seam = tail.len().saturating_sub(1);

    for (index, (frame, before)) in frames.iter_mut().zip(&tail[..seam]).enumerate() {
        *frame = mix(before, frame, ease(index as f64 / seam as f64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::geometry::lerp;

    fn closed<const COUNT: usize>(mut frames: [f64; COUNT], tail: &[f64]) -> [f64; COUNT] {
        close_loop(&mut frames, tail, |from, to, amount| lerp(*from, *to, amount));
        frames
    }

    #[test]
    fn should_begin_where_the_film_ends_and_catch_up_little_by_little() {
        assert_eq!(closed([0.0; 5], &[8.0; 3]), [8.0, 4.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn should_leave_alone_what_already_is_a_loop() {
        assert_eq!(closed([1.0, 2.0, 3.0, 1.0], &[1.0, 2.0]), [1.0, 2.0, 3.0, 1.0]);
        assert_eq!(closed([1.0, 2.0], &[]), [1.0, 2.0]);
    }
}
