mod choice;
mod powercap;
mod threads;

pub use choice::Choice;
pub use powercap::Powercap;
pub use threads::Threads;

/// Describes the valid values of a single gene, and how to search through them.
///
/// Implementors hold only the bounds of the gene. The values themselves are plain data, stored in
/// a [Genome](crate::space::Genome). A control that is disabled is a gene with one valid value.
pub trait Gene {
    type Value: Copy;

    /// A uniformly random valid value.
    fn random(&self) -> Self::Value;

    /// The value at position `index` when spreading `count` values evenly over all valid values.
    fn spread(&self, index: usize, count: usize) -> Self::Value;

    /// Combine two values, where `weight` in [0,1] is the influence of `a` over `b`.
    fn crossover(&self, a: Self::Value, b: Self::Value, weight: f32) -> Self::Value;

    /// Randomly perturb a value, where `strength` in [0,1] scales the size or likelihood of the change.
    fn mutate(&self, value: Self::Value, strength: f32) -> Self::Value;

    /// How different two values are, where 0 means identical and 1 means completely different.
    fn distance(&self, a: Self::Value, b: Self::Value) -> f32;
}

/// Position of `index` in an even spread of `count` values, in [0,1].
fn fraction(index: usize, count: usize) -> f32 {
    debug_assert!(index < count);
    if count <= 1 {
        0.0
    } else {
        index as f32 / (count - 1) as f32
    }
}
