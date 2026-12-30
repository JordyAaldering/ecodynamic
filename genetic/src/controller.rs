use ecodynamic_api::*;
use ecodynamic_core::*;

use crate::chromosome::Chromosome;
use crate::shift::{detect_shift, relative_score_spread};
use crate::space::SearchSpace;
use crate::{GeneticConfig, HardwareCapabilities};

pub struct GeneticController<'a> {
    space: SearchSpace,
    population: Vec<Chromosome>,
    immigration_cooldown: usize,
    sort_descending: bool,
    effective_survival_rate: f32,
    effective_mutation_rate: f32,
    config: &'a GeneticConfig,
    hw_threads: u16,
    // Debugging metadata
    pub generation: usize,
    pub immigration_was_triggered: bool,
}

impl<'a> Controller for GeneticController<'a> {
    fn request(&self, index: usize) -> Demand {
        self.population[index].genome.demand()
    }

    fn evolve(&mut self, samples: Vec<Sample>) {
        debug_assert_eq!(samples.len(), self.population.len());
        let scores: Vec<f32> = samples
            .iter()
            .map(|sample| sample.score(self.config.energy_preference))
            .collect();

        self.generation += 1;
        self.log_scores(&scores);

        self.immigration_was_triggered = self.should_immigrate(&scores);
        self.record_scores(&scores);
        self.rank(&scores);

        let num_survivors = self.num_survivors();
        let num_immigrants = if self.immigration_was_triggered {
            log::debug!("Generation {}: immigration triggered", self.generation);
            self.reset_rates();
            self.num_immigrants()
        } else {
            0
        };

        self.breed(num_survivors, num_immigrants);
        self.immigrate(num_immigrants);
        self.decay_rates();
        self.order();
        log::trace!("Evolve: {:?}", self.population);
    }
}

impl<'a> GeneticController<'a> {
    /// Instead of randomly initialized values, use an even spread over valid configurations to
    /// reduce duplication and increase the chances of finding an optimum immediately.
    pub fn new(
        letterbox_size: usize,
        config: &'a GeneticConfig,
        app: &Properties,
        env: &HardwareCapabilities,
        variants: Vec<i32>,
    ) -> Self {
        let space = SearchSpace::new(app, env, variants);

        let mut population: Vec<_> = (0..letterbox_size)
            .map(|i| Chromosome::new(space.spread(i, letterbox_size)))
            .collect();
        if config.initial_population_descending {
            population.reverse();
        }
        log::trace!("Init: {:?}", population);

        Self {
            space,
            population,
            immigration_cooldown: config.immigration_cooldown_generations,
            sort_descending: !config.initial_population_descending,
            effective_survival_rate: config.survival_rate,
            effective_mutation_rate: config.mutation_rate,
            config,
            hw_threads: env.thread_count,
            generation: 0,
            immigration_was_triggered: false,
        }
    }

    /// Store the number of threads in use by other tasks while the given chromosome is sampled.
    pub fn store_state(&mut self, index: usize, thread_utilization: u16) {
        self.population[index].utilization = thread_utilization;
    }

    /// Whether the workload shifted, unless immigration already occurred recently.
    fn should_immigrate(&mut self, scores: &[f32]) -> bool {
        if self.immigration_cooldown > 0 {
            self.immigration_cooldown -= 1;
            return false;
        }

        let comparable = self
            .population
            .iter()
            .zip(scores)
            .filter_map(|(chromosome, &score)| Some((chromosome.prev_score?, score)));
        let shifted = detect_shift(comparable, self.config);
        if shifted {
            self.immigration_cooldown = self.config.immigration_cooldown_generations;
        }
        shifted
    }

    fn record_scores(&mut self, scores: &[f32]) {
        for (chromosome, &score) in self.population.iter_mut().zip(scores) {
            chromosome.prev_score = Some(score);
        }
    }

    /// Sort the population from best to worst score.
    fn rank(&mut self, scores: &[f32]) {
        let nudge_strength = if self.config.do_nudging {
            // Cap the nudge strength to a fraction of this generation's own relative score spread
            self.config
                .nudge_strength
                .min(relative_score_spread(scores) * self.config.nudge_relative_cap)
        } else {
            0.0
        };

        let mut ranked: Vec<_> = self
            .population
            .drain(..)
            .zip(scores)
            .map(|(chromosome, &score)| {
                let alignment = self.space.alignment(
                    &chromosome.genome,
                    chromosome.utilization,
                    self.hw_threads,
                    self.config.energy_preference,
                );
                (score * (1.0 - alignment * nudge_strength), chromosome)
            })
            .collect();
        ranked.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        self.population = ranked
            .into_iter()
            .map(|(_, chromosome)| chromosome)
            .collect();
    }

    /// There is always at least one survivor, as we need parents to breed from.
    fn num_survivors(&self) -> usize {
        let size = self.population.len();
        round_randomly(size as f32 * self.effective_survival_rate).clamp(1, size)
    }

    fn num_immigrants(&self) -> usize {
        let size = self.population.len();
        round_randomly(size as f32 * self.config.immigration_rate).min(size)
    }

    /// Replace everything between the survivors and the immigrants by children of the survivors.
    ///
    /// If the survivors and immigrants overlap, immigrants take precedence.
    fn breed(&mut self, num_survivors: usize, num_immigrants: usize) {
        let end = self.population.len() - num_immigrants;
        for i in num_survivors..end {
            let mutate = rand::random_bool(self.effective_mutation_rate as f64);
            // The rate doubles as the strength, so mutations become both rarer and smaller over time.
            self.population[i] = Chromosome::breed(
                &self.space,
                &self.population[rand::random_range(0..num_survivors)],
                &self.population[rand::random_range(0..num_survivors)],
                mutate.then_some(self.effective_mutation_rate),
                self.config.immigration_similarity_threshold,
            );
        }
    }

    /// Replace the last chromosomes by an even spread over the search space, or by random
    /// chromosomes if there are too few for a meaningful spread.
    fn immigrate(&mut self, count: usize) {
        let start = self.population.len() - count;
        for (i, chromosome) in self.population[start..].iter_mut().enumerate() {
            let genome = if count <= 3 {
                self.space.random()
            } else {
                self.space.spread(i, count)
            };
            *chromosome = Chromosome::new(genome);
        }
    }

    /// Restart exploration.
    fn reset_rates(&mut self) {
        self.effective_survival_rate = self.config.survival_rate;
        self.effective_mutation_rate = self.config.mutation_rate;
    }

    fn decay_rates(&mut self) {
        let config = self.config;
        self.effective_survival_rate *= 1.0 - config.survival_rate_decay;
        self.effective_mutation_rate = (self.effective_mutation_rate
            * (1.0 - config.mutation_rate_decay))
            .max(config.mutation_rate_min);
        log::debug!(
            "Generation {}: survival rate={:.3}, mutation rate={:.3}",
            self.generation,
            self.effective_survival_rate,
            self.effective_mutation_rate
        );
    }

    /// To minimise changes in the runtime we sort by the recommended power limit
    /// and we oscillate between an increasing and decreasing order.
    fn order(&mut self) {
        let descending = self.sort_descending;
        self.population.sort_by(|a, b| {
            let ordering = a.genome.powercap.total_cmp(&b.genome.powercap);
            if descending {
                ordering.reverse()
            } else {
                ordering
            }
        });
        self.sort_descending = !descending;
    }

    fn log_scores(&self, scores: &[f32]) {
        if log::log_enabled!(log::Level::Debug) {
            let mut sorted = scores.to_vec();
            let median = median(&mut sorted);
            log::debug!(
                "Generation {}: best_score={:.4}, worst_score={:.4}, median_score={:.4}",
                self.generation,
                sorted[0],
                sorted[sorted.len() - 1],
                median
            );
        }
    }
}

/// Round up or down at random, such that the result equals `x` on average.
///
/// This ensures that rates smaller than `1 / population_size` still have an effect.
fn round_randomly(x: f32) -> usize {
    x.floor() as usize + rand::random_bool(x.fract() as f64) as usize
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    fn sample(energy: f32) -> Sample {
        Sample {
            task_id: 0,
            energy,
            runtime: 1.0,
            usertime: None,
        }
    }

    /// Run with every control enabled, and return the most recent generation of demands.
    fn run(
        size: usize,
        args: &[&str],
        generations: usize,
        cost: impl Fn(usize, &Demand) -> f32,
    ) -> (Vec<Demand>, usize) {
        let config = GeneticConfig::parse_from([&["test"], args].concat());
        let app = Properties {
            pid: 0,
            max_threads: 8,
        };
        let env = HardwareCapabilities {
            core_count: 8,
            thread_count: 8,
            max_power_uw: 125_000_000,
            min_power_frac: 0.1,
            max_power_frac: 1.0,
            do_thread_control: true,
            do_pinning_control: true,
            do_power_control: true,
            do_variant_control: true,
        };

        let mut controller = GeneticController::new(size, &config, &app, &env, vec![10, 20, 30]);
        let mut immigrations = 0;
        for generation in 0..generations {
            let samples = (0..size)
                .map(|i| sample(cost(generation, &controller.request(i))))
                .collect();
            controller.evolve(samples);
            assert_eq!(controller.population.len(), size);
            immigrations += controller.immigration_was_triggered as usize;
        }
        (
            (0..size).map(|i| controller.request(i)).collect(),
            immigrations,
        )
    }

    #[test]
    fn finds_the_best_variant() {
        for best in [10, 20, 30] {
            let (demands, _) = run(
                20,
                &[],
                20,
                |_, demand| if demand.variant == best { 1.0 } else { 10.0 },
            );
            let count = demands
                .iter()
                .filter(|demand| demand.variant == best)
                .count();
            assert!(count >= 15, "only {count} of 20 chose variant {best}");
        }
    }

    #[test]
    fn each_task_uses_the_variants_of_its_request() {
        let config = GeneticConfig::parse_from(["test"]);
        let app = Properties {
            pid: 0,
            max_threads: 8,
        };
        let env = HardwareCapabilities {
            core_count: 8,
            thread_count: 8,
            max_power_uw: 125_000_000,
            min_power_frac: 0.1,
            max_power_frac: 1.0,
            do_thread_control: false,
            do_pinning_control: false,
            do_power_control: true,
            do_variant_control: true,
        };
        let letterbox_size = 4.try_into().unwrap();
        let mut tasks = ApplicationContext::new(letterbox_size, |request: &Request| {
            GeneticController::new(4, &config, &app, &env, request.variants.clone())
        });

        for (task_id, variants, expected) in [
            (1, vec![7, 42], [7, 42, 7, 42]),
            (2, vec![5], [5; 4]),
            (3, vec![], [0; 4]),
        ] {
            let request = Request {
                task_id,
                variants,
                problem_size: None,
            };
            let actual = [(); 4].map(|_| {
                let demand = tasks.request(&request);
                // Stay within the first generation, whose variants are deterministic
                let (index, controller) = tasks.current(&request).unwrap();
                assert_eq!(controller.request(index).variant, demand.variant);
                if index < 3 {
                    tasks
                        .push(Sample {
                            task_id,
                            ..sample(1.0)
                        })
                        .unwrap();
                }
                demand.variant
            });
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn immigrates_only_after_a_shift() {
        let (_, stable) = run(20, &[], 20, |_, _| 1.0);
        assert_eq!(stable, 0);
        let (_, shifted) = run(
            20,
            &[],
            20,
            |generation, _| if generation < 15 { 1.0 } else { 2.0 },
        );
        assert_eq!(shifted, 1);
    }

    #[test]
    fn supports_extreme_configurations() {
        let shifting = |generation: usize, _: &Demand| if generation % 5 < 3 { 1.0 } else { 2.0 };
        for size in [1, 2, 3, 20] {
            for rate in ["0.01", "0.5", "1.0"] {
                run(
                    size,
                    &[
                        "--nudge",
                        "--survival-rate",
                        rate,
                        "--immigration-rate",
                        rate,
                        "--immigration-min-matched-scores",
                        "1",
                    ],
                    50,
                    shifting,
                );
            }
        }
    }

    #[test]
    fn random_rounding_is_exact_on_integers() {
        assert_eq!(round_randomly(3.0), 3);
        assert!((3..=4).contains(&round_randomly(3.5)));
    }
}
