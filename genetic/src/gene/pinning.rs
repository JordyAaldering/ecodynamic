use crate::Gene;

/// Strategy used to pin the threads of a chromosome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PinningStrategy {
    /// Let the OS scheduler decide thread placement.
    #[default]
    Free,
}

impl Gene for PinningStrategy {
    fn crossover(&self, other: &Self, t: f32) -> Self {
        if t < 0.5 {
            *self
        } else {
            *other
        }
    }

    fn mutate(&mut self, _strength: f32) -> f32 {
        0.0
    }

    fn distance(&self, other: &Self) -> f32 {
        if self == other { 0.0 } else { 1.0 }
    }
}
