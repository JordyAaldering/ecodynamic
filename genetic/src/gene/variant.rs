use crate::Gene;

/// A task that has multiple implementations, of which one is selected.
///
/// This can be used to represent a choice between different algorithms for
/// solving the same problem, but also for other types of choices, such as
/// a different data layout or a different hardware selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub variant: i32,
}

impl Variant {
    pub fn get_variant(&self) -> i32 {
        self.variant
    }

    pub fn rand(variants: &[i32]) -> Self {
        Self {
            variant: rand::random_range(0..variants.len() as i32),
        }
    }

    pub fn lerp(variants: &[i32], t: f32) -> Self {
        let index = (t * (variants.len() - 1) as f32).round() as usize;
        Self {
            variant: variants[index],
        }
    }
}

impl Gene for Variant {
    fn crossover(&self, other: &Self, t: f32) -> Self {
        if t < 0.5 {
            Self { variant: self.variant }
        } else {
            Self { variant: other.variant }
        }
    }

    fn mutate(&mut self, _strength: f32) -> f32 {
        0.0
    }

    fn distance(&self, other: &Self) -> f32 {
        if self == other { 0.0 } else { 1.0 }
    }
}
