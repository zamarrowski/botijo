use crate::core::geometry::{Point, TAU, lerp};

pub(crate) fn wave(time: f64, period: f64) -> f64 {
    wave_from(time, period, 0.0)
}

pub(crate) fn wave_from(time: f64, period: f64, offset: f64) -> f64 {
    ((time / period + offset) * TAU).sin()
}

pub(crate) fn noise(step: f64, phase: f64) -> f64 {
    let value = (step * 127.1 + phase * 311.7).sin() * 43_758.545_3;

    value - value.floor()
}

pub(crate) fn ease(progress: f64) -> f64 {
    let t = progress.clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}

/// Goes from value to value. `progress` is 0 on the first, 1 on the last.
pub(crate) fn trace(values: &[f64], progress: f64) -> f64 {
    let last = values.len().saturating_sub(1);
    let way = progress.clamp(0.0, 1.0) * last as f64;
    let step = way.floor() as usize;
    let Some(from) = values.get(step) else { return 0.0 };

    lerp(*from, *values.get(step + 1).unwrap_or(from), ease(way - step as f64))
}

/// Splits time into steps, and says how far along the last one it is. Some
/// last longer than others, so nothing ticks.
pub(crate) fn pace(time: f64, seconds: f64) -> [f64; 2] {
    let way = time / seconds + wave(time, seconds * 4.0) * 0.25;
    let step = way.floor();

    [step, way - step]
}

const BLINK_EVERY: f64 = 3.6;
const BLINK_HALF: f64 = 0.085;

/// How shut the eyes are at a moment of a blink.
pub(crate) fn lid_at(elapsed: f64) -> f64 {
    (1.0 - (elapsed - BLINK_HALF).abs() / BLINK_HALF).max(0.0)
}

pub(crate) fn blink_at(time: f64, phase: f64) -> f64 {
    let step = (time / BLINK_EVERY).floor();
    let elapsed = time - step * BLINK_EVERY - noise(step, phase) * (BLINK_EVERY - 0.8);
    let twice = noise(step + 0.5, phase) > 0.78;

    lid_at(elapsed).max(if twice { lid_at(elapsed - 0.27) } else { 0.0 })
}

const GLANCE_EVERY: f64 = 2.3;

pub(crate) fn glance_at(time: f64, phase: f64) -> Point {
    let step = (time / GLANCE_EVERY + phase).floor();

    if noise(step, phase) < 0.5 {
        return [0.0, 0.0];
    }

    [noise(step + 0.25, phase) * 1.7 - 0.85, noise(step + 0.75, phase) * 1.1 - 0.6]
}

/// How loud somebody who is only pretending to speak is.
pub(crate) fn babble(time: f64) -> f64 {
    let phrase = ease(wave(time, 3.1) * 1.4 + 0.95);
    let syllable = 0.36
        + 0.34 * wave(time, 0.21)
        + 0.24 * wave_from(time, 0.34, 0.3)
        + 0.18 * wave_from(time, 0.13, 0.7);

    syllable.max(0.0) * phrase
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_trace_through_every_value() {
        let values = [0.0, 2.0, -1.0];

        assert_eq!([0.0, 0.5, 1.0, 4.0].map(|at| trace(&values, at)), [0.0, 2.0, -1.0, -1.0]);
        assert_eq!(trace(&[3.0], 0.7), 3.0);
        assert_eq!(trace(&[], 0.7), 0.0);
    }
}
