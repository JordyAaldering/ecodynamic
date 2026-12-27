mod pinning;
mod powercap;
mod threads;
mod variant;

pub(crate) use pinning::PinningStrategy;
pub(crate) use powercap::Powercap;
pub(crate) use threads::ThreadCount;
pub(crate) use variant::Variant;

pub trait Gene {
    fn crossover(&self, other: &Self, t: f32) -> Self;

    /// Randomly mutate this gene. Returns a value between 0
    /// and 1 indicating how much the gene changed, where 0
    /// means no change and 1 means a complete change.
    fn mutate(&mut self, strength: f32) -> f32;

    /// Returns a value between 0 and 1 indicating how similar
    /// this gene is to another gene, where 0 means identical
    /// and 1 means completely different.
    fn distance(&self, other: &Self) -> f32;
}

impl<G: Gene> Gene for Option<G> {
    fn crossover(&self, other: &Self, t: f32) -> Self {
        debug_assert!(self.is_some() == other.is_some());
        if let (Some(g1), Some(g2)) = (self, other) {
            Some(g1.crossover(g2, t))
        } else {
            None
        }
    }

    fn mutate(&mut self, strength: f32) -> f32 {
        if let Some(gene) = self {
            let d = gene.mutate(strength);
            debug_assert!(d >= 0.0 && d <= 1.0);
            d
        } else {
            0.0
        }
    }

    fn distance(&self, other: &Self) -> f32 {
        match (self, other) {
            (Some(g1), Some(g2)) => {
                let d = g1.distance(g2);
                debug_assert!(d >= 0.0 && d <= 1.0);
                d
            }
            (None, None) => 0.0,
            _ => 1.0,
        }
    }
}
