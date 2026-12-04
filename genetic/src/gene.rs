mod thread_count;
mod pinning_strategy;
mod powercap;
mod variant;

pub(crate) use thread_count::ThreadCount;
pub(crate) use pinning_strategy::PinningStrategy;
pub(crate) use powercap::Powercap;
pub(crate) use variant::Variant;

pub trait Gene {
    fn crossover(&self, other: &Self, t: f32) -> Self;

    fn mutate(&mut self, strength: f32) -> f32;

    fn similarity(&self, other: &Self) -> f32;
}

impl<G: Gene> Gene for Option<G> {
    fn crossover(&self, other: &Self, t: f32) -> Self {
        self.as_ref().map(|gene| gene.crossover(other.as_ref().unwrap(), t))
    }

    fn mutate(&mut self, strength: f32) -> f32 {
        self.as_mut().map(|gene| gene.mutate(strength)).unwrap_or(1.0)
    }

    fn similarity(&self, other: &Self) -> f32 {
        self.as_ref().map(|gene| gene.similarity(other.as_ref().unwrap())).unwrap_or(1.0)
    }
}
