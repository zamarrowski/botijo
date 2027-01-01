/// Measures how loud a sound is, so that a bot can lip-sync to it.
///
/// ```
/// use botijo::{Bot, Meter, Options, State};
///
/// let mut bot = Bot::new(Options::new("ada").state(State::Speaking));
/// let mut meter = Meter::new();
///
/// // As the samples come, from -1 to 1, with the seconds since the last ones:
/// let samples = [0.0; 1024];
///
/// bot.set_level(meter.hear(&samples, 0.02));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meter {
    level: f64,
}

const FLOOR: f64 = -52.0;
const RANGE: f64 = 38.0;
const ATTACK: f64 = 34.0;
const RELEASE: f64 = 10.0;

fn loudness(samples: &[f32]) -> f64 {
    // A single sample that is not a number would leave it deaf for good.
    let sound = samples.iter().filter(|sample| sample.is_finite());
    let power: f64 = sound.map(|sample| f64::from(*sample).powi(2)).sum();
    let decibels = 10.0 * (power / samples.len().max(1) as f64 + 1e-9).log10();

    ((decibels - FLOOR) / RANGE).clamp(0.0, 1.0)
}

impl Meter {
    /// A meter that has heard nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Hears some samples, from -1 to 1, and says how loud it is. It goes up
    /// at once and down little by little, as a mouth does.
    pub fn hear(&mut self, samples: &[f32], seconds: f64) -> f64 {
        let target = loudness(samples);
        let rate = if target > self.level { ATTACK } else { RELEASE };

        self.level += (target - self.level) * (1.0 - (-rate * seconds.max(0.0)).exp());
        self.level
    }

    /// How loud it was the last time it heard something, from 0 to 1.
    pub fn level(&self) -> f64 {
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_go_up_faster_than_down() {
        let mut meter = Meter::new();
        let loud = meter.hear(&[0.5; 256], 0.05);
        let quiet = meter.hear(&[0.0; 256], 0.05);

        assert!(loud > 0.7 && quiet > 0.4 && quiet < loud, "{loud} {quiet}");
    }

    #[test]
    fn should_not_mind_samples_that_are_not_numbers() {
        let mut meter = Meter::new();

        meter.hear(&[f32::NAN, f32::INFINITY], 0.05);
        assert!(meter.hear(&[0.5; 256], 0.05) > 0.7);
    }

    #[test]
    fn should_be_silent_without_samples() {
        assert!(Meter::new().hear(&[], 1.0) < 1e-6);
    }
}
