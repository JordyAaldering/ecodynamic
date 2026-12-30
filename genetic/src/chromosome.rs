use crate::space::{Genome, SearchSpace};

/// A member of the population: a configuration, and what we have observed about it.
#[derive(Clone, Debug)]
pub struct Chromosome {
    pub genome: Genome,
    /// The expected score of this chromosome, based on the previous generation.
    ///
    /// Only known if the chromosome survived, or if it is a child that closely resembles two
    /// parents with known scores. Used to detect workload shifts.
    pub prev_score: Option<f32>,
    /// The number of threads in use by other tasks at the time this chromosome was sampled.
    pub utilization: u16,
}

impl Chromosome {
    pub fn new(genome: Genome) -> Self {
        Self {
            genome,
            prev_score: None,
            utilization: 0,
        }
    }

    /// Combine two parents into a child, which is mutated if a `mutation_strength` is given.
    ///
    /// Shift detection relies on comparing the previous and current scores of similar chromosomes.
    /// With the default survival rate of only 15%, not enough scores would survive each generation
    /// to detect a shift. So if the parents are similar, and mutation did not change the child much,
    /// the child inherits the weighted average of their scores.
    pub fn breed(
        space: &SearchSpace,
        a: &Self,
        b: &Self,
        mutation_strength: Option<f32>,
        similarity_threshold: f32,
    ) -> Self {
        let similar = |a, b| space.distance(a, b) <= similarity_threshold;

        let weight = rand::random_range(0.0..=1.0);
        let crossed = space.crossover(&a.genome, &b.genome, weight);
        let genome = mutation_strength.map_or(crossed, |strength| space.mutate(&crossed, strength));

        let prev_score = match (a.prev_score, b.prev_score) {
            (Some(score_a), Some(score_b))
                if similar(&a.genome, &b.genome) && similar(&crossed, &genome) =>
            {
                Some(score_a * weight + score_b * (1.0 - weight))
            }
            _ => None,
        };

        Self {
            prev_score,
            ..Self::new(genome)
        }
    }
}
