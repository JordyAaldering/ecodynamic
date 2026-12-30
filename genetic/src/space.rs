use ecodynamic_api::*;

use crate::HardwareCapabilities;
use crate::gene::*;

/// Strategy used to pin threads to cores.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pinning {
    /// Let the OS scheduler decide thread placement.
    #[default]
    Free,
}

impl Pinning {
    const ALL: &[Self] = &[Self::Free];
}

/// A single configuration: one value for every gene in the [SearchSpace].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Genome {
    pub threads: u16,
    pub pinning: Pinning,
    pub powercap: f32,
    pub variant: i32,
}

impl Genome {
    pub fn demand(&self) -> Demand {
        Demand {
            num_threads: self.threads,
            powercap_pct: self.powercap,
            variant: self.variant,
        }
    }
}

/// The valid values of every gene, and the genetic operators over whole genomes.
///
/// To add a gene, add a field here and to [Genome]. The compiler then points out every operator
/// that must handle it, because none of them use `..` to skip fields.
#[derive(Clone, Debug)]
pub struct SearchSpace {
    threads: Threads,
    pinning: Choice<Pinning>,
    powercap: Powercap,
    variant: Choice<i32>,
}

impl SearchSpace {
    /// Controls that are disabled get a single valid value, so they need no special treatment elsewhere.
    pub fn new(app: &Properties, env: &HardwareCapabilities, variants: Vec<i32>) -> Self {
        let max_threads = app.max_threads.max(1);
        let default_variant = variants
            .first()
            .copied()
            .unwrap_or(Demand::default().variant);

        Self {
            threads: if env.do_thread_control {
                Threads::new(1, max_threads)
            } else {
                Threads::fixed(max_threads)
            },
            pinning: if env.do_pinning_control {
                Choice::new(Pinning::ALL.to_vec())
            } else {
                Choice::fixed(Pinning::default())
            },
            powercap: if env.do_power_control {
                Powercap::new(env.min_power_frac, env.max_power_frac)
            } else {
                Powercap::fixed(env.max_power_frac)
            },
            variant: if env.do_variant_control && !variants.is_empty() {
                Choice::new(variants)
            } else {
                Choice::fixed(default_variant)
            },
        }
    }

    pub fn random(&self) -> Genome {
        Genome {
            threads: self.threads.random(),
            pinning: self.pinning.random(),
            powercap: self.powercap.random(),
            variant: self.variant.random(),
        }
    }

    pub fn spread(&self, index: usize, count: usize) -> Genome {
        Genome {
            threads: self.threads.spread(index, count),
            pinning: self.pinning.spread(index, count),
            powercap: self.powercap.spread(index, count),
            variant: self.variant.spread(index, count),
        }
    }

    /// The same weight is used for every gene, as e.g. lowering the number of threads typically
    /// enables a reduction in the power limit, and vice versa.
    pub fn crossover(&self, a: &Genome, b: &Genome, weight: f32) -> Genome {
        Genome {
            threads: self.threads.crossover(a.threads, b.threads, weight),
            pinning: self.pinning.crossover(a.pinning, b.pinning, weight),
            powercap: self.powercap.crossover(a.powercap, b.powercap, weight),
            variant: self.variant.crossover(a.variant, b.variant, weight),
        }
    }

    pub fn mutate(&self, genome: &Genome, strength: f32) -> Genome {
        Genome {
            threads: self.threads.mutate(genome.threads, strength),
            pinning: self.pinning.mutate(genome.pinning, strength),
            powercap: self.powercap.mutate(genome.powercap, strength),
            variant: self.variant.mutate(genome.variant, strength),
        }
    }

    /// The distance between the two genomes' most different genes, in [0,1].
    pub fn distance(&self, a: &Genome, b: &Genome) -> f32 {
        let Self {
            threads,
            pinning,
            powercap,
            variant,
        } = self;
        [
            threads.distance(a.threads, b.threads),
            pinning.distance(a.pinning, b.pinning),
            powercap.distance(a.powercap, b.powercap),
            variant.distance(a.variant, b.variant),
        ]
        .into_iter()
        .fold(0.0, f32::max)
    }

    /// How well a genome matches secondary preferences, in [0,1] where 1 is perfectly aligned.
    pub fn alignment(
        &self,
        genome: &Genome,
        utilization: u16,
        hw_threads: u16,
        energy_preference: f32,
    ) -> f32 {
        let threads = self
            .threads
            .alignment(genome.threads, utilization, hw_threads);
        let powercap = self.powercap.alignment(genome.powercap, energy_preference);
        (threads + powercap) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(enabled: bool, variants: Vec<i32>) -> SearchSpace {
        let app = Properties {
            pid: 0,
            max_threads: 8,
        };
        let env = HardwareCapabilities {
            core_count: 8,
            thread_count: 16,
            max_power_uw: 125_000_000,
            min_power_frac: 0.2,
            max_power_frac: 0.9,
            do_thread_control: enabled,
            do_pinning_control: enabled,
            do_power_control: enabled,
            do_variant_control: enabled,
        };
        SearchSpace::new(&app, &env, variants)
    }

    fn assert_valid(genome: &Genome, variants: &[i32]) {
        assert!((1..=8).contains(&genome.threads), "{genome:?}");
        assert!((0.2..=0.9).contains(&genome.powercap), "{genome:?}");
        assert!(variants.contains(&genome.variant), "{genome:?}");
    }

    #[test]
    fn operators_stay_within_bounds() {
        let variants = [7, 42, -3];
        let space = space(true, variants.to_vec());
        for _ in 0..10_000 {
            let (a, b) = (space.random(), space.random());
            let child = space.crossover(&a, &b, rand::random_range(0.0..=1.0));
            let mutated = space.mutate(&child, 1.0);
            for genome in [a, b, child, mutated] {
                assert_valid(&genome, &variants);
            }
        }
    }

    #[test]
    fn disabled_controls_never_change() {
        let space = space(false, vec![7, 42]);
        let expected = Genome {
            threads: 8,
            pinning: Pinning::Free,
            powercap: 0.9,
            variant: 7,
        };
        assert_eq!(space.random(), expected);
        assert_eq!(space.spread(3, 20), expected);
        assert_eq!(space.mutate(&expected, 1.0), expected);
        assert_eq!(space.crossover(&expected, &expected, 0.3), expected);
    }

    #[test]
    fn variant_control_without_variants_uses_default() {
        assert_eq!(space(true, vec![]).random().variant, 0);
    }

    #[test]
    fn spread_covers_bounds_and_mixes_variants() {
        let space = space(true, vec![7, 42]);
        let genomes: Vec<_> = (0..20).map(|i| space.spread(i, 20)).collect();
        assert_eq!((genomes[0].threads, genomes[0].powercap), (1, 0.2));
        assert_eq!((genomes[19].threads, genomes[19].powercap), (8, 0.9));
        for half in genomes.chunks(10) {
            assert!(half.iter().any(|g| g.variant == 7));
            assert!(half.iter().any(|g| g.variant == 42));
        }
        assert_valid(&space.spread(0, 1), &[7, 42]);
    }

    #[test]
    fn crossover_weight_favours_the_same_parent_for_every_gene() {
        let space = space(true, vec![7, 42]);
        let a = Genome {
            threads: 1,
            pinning: Pinning::Free,
            powercap: 0.2,
            variant: 7,
        };
        let b = Genome {
            threads: 8,
            pinning: Pinning::Free,
            powercap: 0.9,
            variant: 42,
        };
        assert_eq!(space.crossover(&a, &b, 1.0), a);
        assert_eq!(space.crossover(&a, &b, 0.0), b);
    }

    #[test]
    fn distance_considers_every_gene() {
        let space = space(true, vec![7, 42]);
        let a = Genome {
            threads: 4,
            pinning: Pinning::Free,
            powercap: 0.5,
            variant: 7,
        };
        assert_eq!(space.distance(&a, &a), 0.0);
        assert_eq!(space.distance(&a, &Genome { threads: 5, ..a }), 1.0);
        assert_eq!(
            space.distance(
                &a,
                &Genome {
                    powercap: 0.75,
                    ..a
                }
            ),
            0.25
        );
        assert_eq!(space.distance(&a, &Genome { variant: 42, ..a }), 1.0);
    }

    #[test]
    fn alignment_peaks_at_preferred_power_without_oversubscription() {
        let space = space(true, vec![]);
        let a = Genome {
            threads: 8,
            pinning: Pinning::Free,
            powercap: 0.5,
            variant: 0,
        };
        assert_eq!(space.alignment(&a, 8, 16, 1.0), 1.0);
        assert!(space.alignment(&a, 9, 16, 1.0) < 1.0);
        assert!(
            space.alignment(
                &Genome {
                    powercap: 0.55,
                    ..a
                },
                8,
                16,
                1.0
            ) < 1.0
        );
    }
}
