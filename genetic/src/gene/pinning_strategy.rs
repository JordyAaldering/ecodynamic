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
        1.0
    }

    fn similarity(&self, other: &Self) -> f32 {
        (self == other).into()
    }
}
