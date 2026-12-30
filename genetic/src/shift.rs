use ecodynamic_core::median;

use crate::GeneticConfig;

/// Detect whether program behaviour shifted between generations.
///
/// Takes `(previous, current)` scores of comparable configurations only, so that workload shifts
/// are not confused with unrelated configuration changes.
/// For each pair we compute the relative score change and take the median. We also compute the
/// median absolute deviation (MAD) of those changes.
/// A shift is detected only when the median change is large enough and clearly
/// exceeds the spread of the paired deltas.
/// The goal is to answer a local question: did the workload change since the last
/// time these comparable configurations were observed? That keeps the logic simple
/// and avoids state that must be carried across many generations.
pub fn detect_shift(scores: impl IntoIterator<Item = (f32, f32)>, config: &GeneticConfig) -> bool {
    // Use a relative change metric to normalize across tasks with different absolute scales.
    let mut deltas: Vec<f32> = scores
        .into_iter()
        .map(|(previous, current)| (current / (previous + f32::EPSILON) - 1.0).abs())
        .collect();

    log::debug!("Shift detection: {} comparable chromosomes", deltas.len());
    if deltas.is_empty() || deltas.len() < config.immigration_min_matched_scores {
        return false;
    }

    let change = median(&mut deltas);
    log::trace!(
        "Shift detection: delta={:.3}, threshold={:.3}",
        change,
        config.immigration_change_threshold
    );
    if change < config.immigration_change_threshold {
        return false;
    }

    let mut deviations: Vec<f32> = deltas.iter().map(|delta| (delta - change).abs()).collect();
    let robustness = change / (median(&mut deviations) + f32::EPSILON);
    let detected = robustness >= config.immigration_robustness_threshold;
    if detected {
        log::debug!(
            "Shift detected: change={:.2}%, robustness={:.2}",
            change * 100.0,
            robustness
        );
    }
    detected
}

/// Median absolute deviation of the scores relative to their median, i.e. a measure of
/// how spread out this generation's scores are, independent of their absolute magnitude.
pub fn relative_score_spread(scores: &[f32]) -> f32 {
    let median_score = median(&mut scores.to_vec());
    if median_score.abs() < f32::EPSILON {
        return 0.0;
    }

    let mut deviations: Vec<f32> = scores
        .iter()
        .map(|&score| (score - median_score).abs() / median_score)
        .collect();
    median(&mut deviations)
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    fn detect(scores: &[(f32, f32)]) -> bool {
        detect_shift(scores.iter().copied(), &GeneticConfig::parse_from(["test"]))
    }

    #[test]
    fn detects_consistent_change() {
        assert!(detect(&[(1.0, 1.5); 10]));
        assert!(detect(&[(1.0, 0.5); 10]));
    }

    #[test]
    fn ignores_small_inconsistent_or_scarce_changes() {
        assert!(!detect(&[]));
        assert!(!detect(&[(1.0, 1.01); 10]));
        assert!(!detect(&[(1.0, 1.5); 4]));
        assert!(!detect(&[
            (1.0, 1.0),
            (1.0, 1.2),
            (1.0, 1.4),
            (1.0, 1.6),
            (1.0, 1.8)
        ]));
    }
}
