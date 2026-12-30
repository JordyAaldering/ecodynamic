use ecodynamic_core::lerp;

use super::{Gene, fraction};

/// Power limit as a fraction of the maximum power, between `min` and `max` (inclusive).
#[derive(Clone, Debug)]
pub struct Powercap {
    min: f32,
    max: f32,
}

impl Powercap {
    pub fn new(min: f32, max: f32) -> Self {
        assert!(
            0.0 <= min && min <= max && max <= 1.0,
            "invalid power range: {min}..={max}"
        );
        Self { min, max }
    }

    pub fn fixed(value: f32) -> Self {
        Self::new(value, value)
    }

    pub fn is_fixed(&self) -> bool {
        self.min == self.max
    }

    /// How close this power limit is to the limit suggested by the energy preference, in [0,1].
    ///
    /// Prefers maximum power when runtime-oriented, and half power when energy-oriented.
    pub fn alignment(&self, powercap: f32, energy_preference: f32) -> f32 {
        if self.is_fixed() {
            return 1.0;
        }
        let target = 1.0 - 0.5 * energy_preference;
        1.0 - (powercap - target).abs()
    }
}

impl Gene for Powercap {
    type Value = f32;

    fn random(&self) -> f32 {
        rand::random_range(self.min..=self.max)
    }

    fn spread(&self, index: usize, count: usize) -> f32 {
        lerp(self.min, self.max, fraction(index, count))
    }

    fn crossover(&self, a: f32, b: f32, weight: f32) -> f32 {
        lerp(b, a, weight).clamp(self.min, self.max)
    }

    /// Move the power limit up or down by at most `strength`.
    fn mutate(&self, value: f32, strength: f32) -> f32 {
        (value + rand::random_range(-strength..=strength)).clamp(self.min, self.max)
    }

    fn distance(&self, a: f32, b: f32) -> f32 {
        (a - b).abs()
    }
}
