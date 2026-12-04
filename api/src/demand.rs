use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Demand {
    /// Recommended number of threads.
    pub num_threads: u16,
    /// Recommemded system-wide CPU power limit.
    #[serde(skip)]
    pub powercap_pct: f32,
    /// A task that has multiple implementations, of which one is selected.
    /// If variants were provided; this is the variant that was selected for execution.
    #[serde(default)]
    pub variant: i32,
}

impl Default for Demand {
    fn default() -> Self {
        Self {
            num_threads: 1,
            powercap_pct: 1.0,
            variant: 0,
        }
    }
}
