use crate::Gene;

use ecodynamic_core::*;

#[derive(Debug)]
pub struct ThreadCount {
    pub num_threads: u16,
    pub max_threads: u16,
    /// The number of threads that are already being used by other processes on the
    /// system at the time this chromosome was sampled. This is used to calculate the
    /// alignment of this chromosome with the system's current thread utilization.
    pub utilization: Option<u16>,
}

impl ThreadCount {
    pub fn rand(max_threads: u16) -> Self {
        Self {
            num_threads: rand::random_range(1..=max_threads),
            max_threads,
            utilization: None,
        }
    }

    pub fn lerp(max_threads: u16, t: f32) -> Self {
        Self {
            num_threads: lerp(1.0, max_threads as f32, t).round() as u16,
            max_threads,
            utilization: None,
        }
    }

    pub fn get_num_threads(&self) -> u16 {
        self.num_threads
    }

    pub fn set_utilization(&mut self, utilization: u16) {
        self.utilization = Some(utilization);
    }

    pub fn alignment(&self, hw_available_threads: u16) -> f32 {
        let total_threads = self.num_threads + self.utilization.unwrap();
        if total_threads <= hw_available_threads {
            1.0
        } else {
            let oversubscription = total_threads - hw_available_threads;
            1.0 - (oversubscription as f32 / hw_available_threads as f32).clamp(0.0, 1.0)
        }
    }
}

impl Gene for ThreadCount {
    fn crossover(&self, other: &Self, t: f32) -> Self {
        let num_threads = (self.num_threads as f32 * t + other.num_threads as f32 * (1.0 - t)).round() as u16;
        Self { num_threads, max_threads: self.max_threads, utilization: None }
    }

    fn mutate(&mut self, strength: f32) -> f32 {
        if rand::random_bool(strength as f64) {
            self.num_threads = if rand::random_bool(0.5) { self.num_threads.saturating_sub(1) } else { self.num_threads.saturating_add(1) };
            self.num_threads = self.num_threads.clamp(1, self.max_threads);
            1.0
        } else {
            0.0
        }
    }

    fn distance(&self, other: &Self) -> f32 {
        if self.num_threads == other.num_threads { 0.0 } else { 1.0 }
    }
}

impl PartialEq for ThreadCount {
    fn eq(&self, other: &Self) -> bool {
        self.num_threads == other.num_threads
    }
}

impl PartialOrd for ThreadCount {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.num_threads.partial_cmp(&other.num_threads)
    }
}
