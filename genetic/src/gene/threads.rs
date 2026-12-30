use ecodynamic_core::lerp;

use super::{Gene, fraction};

/// Number of threads, between `min` and `max` (inclusive).
#[derive(Clone, Debug)]
pub struct Threads {
    min: u16,
    max: u16,
}

impl Threads {
    pub fn new(min: u16, max: u16) -> Self {
        assert!(min <= max, "invalid thread range: {min}..={max}");
        Self { min, max }
    }

    pub fn fixed(value: u16) -> Self {
        Self::new(value, value)
    }

    pub fn is_fixed(&self) -> bool {
        self.min == self.max
    }

    /// How well this thread count avoids oversubscribing the system, in [0,1].
    ///
    /// `utilization` is the number of threads already in use by other tasks.
    pub fn alignment(&self, num_threads: u16, utilization: u16, hw_threads: u16) -> f32 {
        if self.is_fixed() {
            return 1.0;
        }
        let total = num_threads.saturating_add(utilization);
        let oversubscription = total.saturating_sub(hw_threads);
        1.0 - (oversubscription as f32 / hw_threads as f32).min(1.0)
    }
}

impl Gene for Threads {
    type Value = u16;

    fn random(&self) -> u16 {
        rand::random_range(self.min..=self.max)
    }

    fn spread(&self, index: usize, count: usize) -> u16 {
        lerp(self.min as f32, self.max as f32, fraction(index, count)).round() as u16
    }

    fn crossover(&self, a: u16, b: u16, weight: f32) -> u16 {
        lerp(b as f32, a as f32, weight).round() as u16
    }

    /// Add or remove a single thread, with probability `strength`.
    fn mutate(&self, value: u16, strength: f32) -> u16 {
        if !rand::random_bool(strength as f64) {
            return value;
        }
        let mutated = if rand::random() {
            value.saturating_add(1)
        } else {
            value.saturating_sub(1)
        };
        mutated.clamp(self.min, self.max)
    }

    /// Scores of different thread counts are never comparable, no matter how close they are.
    fn distance(&self, a: u16, b: u16) -> f32 {
        if a == b { 0.0 } else { 1.0 }
    }
}
