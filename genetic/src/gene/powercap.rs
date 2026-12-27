use crate::Gene;

use ecodynamic_core::*;

#[derive(Debug)]
pub struct Powercap {
    pub powercap: f32,
    pub min_power: f32,
    pub max_power: f32,
}

impl Powercap {
    pub fn rand(min_power: f32, max_power: f32) -> Self {
        Self {
            powercap: rand::random_range(min_power..=max_power),
            min_power,
            max_power,
        }
    }

    pub fn lerp(min_power: f32, max_power: f32, t: f32) -> Self {
        Self {
            powercap: lerp(min_power, max_power, t),
            min_power,
            max_power,
        }
    }

    pub fn get_powercap(&self) -> f32 {
        self.powercap
    }

    /// How well this gene matches the secondary preference of a power limit proportional to `energy_preference`.
    ///
    /// Prefer power limits proportional to (1 - energy_preference / 2)
    /// So maximum power at runtime-oriented, and half power at energy-oriented
    pub fn alignment(&self, energy_preference: f32) -> f32 {
        let target_power = 1.0 - 0.5 * energy_preference;
        1.0 - (self.powercap - target_power).abs().clamp(self.min_power, self.max_power)
    }
}

impl Gene for Powercap {
    fn crossover(&self, other: &Self, t: f32) -> Self {
        let powercap = self.powercap * t + other.powercap * (1.0 - t);
        Self { powercap, min_power: self.min_power, max_power: self.max_power }
    }

    fn mutate(&mut self, strength: f32) -> f32 {
        let previous_powercap = self.powercap;
        let delta = rand::random_range(-strength..=strength);
        self.powercap = (self.powercap + delta).clamp(self.min_power, self.max_power);
        (self.powercap - previous_powercap).abs()
    }

    fn distance(&self, other: &Self) -> f32 {
        (self.powercap - other.powercap).abs()
    }
}

impl PartialEq for Powercap {
    fn eq(&self, other: &Self) -> bool {
        self.powercap == other.powercap
    }
}

impl PartialOrd for Powercap {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.powercap.partial_cmp(&other.powercap)
    }
}
