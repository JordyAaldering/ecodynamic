use clap::Parser;

#[derive(Clone, Debug, Parser)]
pub struct GeneticConfig {
    /// Describes the importance of optimising for energy efficiency over runtime performance.
    /// A value of 1 means that only energy efficiency is optimised for, while
    /// a value of 0 means that only runtime performance is optimised for.
    #[clap(short('a'), long, default_value_t = 0.9)]
    pub energy_preference: f32,

    /// Enable nudging of chromosomes towards secondary preferences, such as core sharing and power limit proportional to energy preference.
    #[arg(long("nudge"))]
    pub do_nudging: bool,
    /// Upper bound on the influence secondary preferences ("nudges") may have
    /// on a chromosome's score, expressed as a fraction of that score.
    ///
    /// Nudges are applied multiplicatively rather than as a fixed offset, so they can only ever
    /// re-order chromosomes whose raw scores already fall within this fraction of one another;
    /// they can never override a clearly better scoring chromosome.
    /// The effective nudge is additionally capped by [GeneticConfig::nudge_relative_cap] so a fixed
    /// percentage doesn't dominate on flat score landscapes or become irrelevant on steep ones.
    ///
    /// Range: [0,1]
    #[arg(long, default_value_t = 0.05)]
    pub nudge_strength: f32,
    /// Caps the effective nudge strength to this fraction of the current generation's own
    /// relative score spread. This keeps nudges proportional to how much the scores actually
    /// vary this generation, rather than always applying the full [GeneticConfig::nudge_strength].
    ///
    /// Range: [0,1]
    #[arg(long, default_value_t = 0.5)]
    pub nudge_relative_cap: f32,

    /// By default, the first chromosomes will have low thread counts and power limits,
    /// and the last chromosomes will have high thread counts and power limits.
    /// Setting this value to true reverses this order.
    #[arg(long)]
    pub initial_population_descending: bool,

    /// Genetic algorithm survival rate. Controls the fraction of the population that
    /// survives into the next generation as elite individuals.
    ///
    /// Range: (0,1]
    #[arg(long, default_value_t = 0.15)]
    pub survival_rate: f32,
    /// Survival rate decay factor. After each generation, the effective survival rate
    /// is multiplied by this factor. A decay of 0 means that no decay occurs. A decay
    /// of 0.5 means that after every generation, the effective survival rate is halved.
    /// This allows faster convergence when there is a wide range of good configurations,
    /// which would otherwise cause high variability in the selected chromosomes.
    ///
    /// Range: [0,1]
    #[arg(long, default_value_t = 0.01)]
    pub survival_rate_decay: f32,

    /// Mutation rate: probability that a child chromosome is mutated after crossover.
    /// Also determines the strength of the mutation: the maximum change in power limit, and the
    /// probability that a thread count or variant changes.
    ///
    /// Range: (0,1]
    #[arg(long, default_value_t = 0.3)]
    pub mutation_rate: f32,
    /// Mutation rate decay factor. After each generation, the effective mutation rate
    /// is multiplied by this factor. A decay of 0 means that no decay occurs. A decay
    /// of 0.5 means that after every generation, the effective mutation rate is halved.
    /// This allows aggressive exploration early on and fine-tuning as the population converges.
    ///
    /// Range: [0,1]
    #[arg(long, default_value_t = 0.3)]
    pub mutation_rate_decay: f32,
    /// Minimum mutation rate after decay. The effective mutation rate will never drop below this.
    ///
    /// Range: (0,1]
    #[arg(long, default_value_t = 0.01)]
    pub mutation_rate_min: f32,

    /// Immigration can result in very poor chromosomes and might thus be very costly. We want to
    /// avoid immigration to occur in every evolution step. Setting the value to less than
    /// 1 / population_size ensures this.
    ///
    /// Range: (0,1]
    #[arg(long, default_value_t = 1.0)]
    pub immigration_rate: f32,
    /// Minimum median relative score change required to trigger immigration.
    #[arg(long, default_value_t = 0.075)]
    pub immigration_change_threshold: f32,
    /// Minimum robust z-like score required to trigger immigration.
    /// This is the ratio of median change to MAD (median absolute deviation).
    /// Higher values require more consistent shifts across chromosomes, filtering
    /// out random noise while still detecting genuine workload changes.
    #[arg(long, default_value_t = 10.0)]
    pub immigration_robustness_threshold: f32,
    /// Minimum number of comparable chromosomes needed before trigger detection is active.
    ///
    /// Although it may seem unlikely that 5 of the 20 chromosomes have similar scores, as
    /// chromosomes initially spread the configuration space, note that as the controller
    /// converges, chromosomes will start to cluster together, resulting in similar scores.
    /// Thus, this happens to produce exactly the behaviour we want: before convergence immigration
    /// is unlikely to trigger, which is good because we have no way of telling whether score
    /// changes are due to workload shifts or just the exploration process. After convergence
    /// chromosomes are more similar, and score changes are more likely to be due to workload shifts.
    #[arg(long, default_value_t = 5)]
    pub immigration_min_matched_scores: usize,
    /// Maximum allowed per-parameter change when reusing a previous score.
    #[arg(long, default_value_t = 0.03)]
    pub immigration_similarity_threshold: f32,
    /// Number of generations to wait before allowing immigration to trigger again.
    #[arg(long, default_value_t = 3)]
    pub immigration_cooldown_generations: usize,
}
