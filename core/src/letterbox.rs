use std::{mem, num::NonZeroUsize};

use ecodynamic_api::Sample;

pub struct Letterbox {
    size: NonZeroUsize,
    samples: Vec<Sample>,
}

impl Letterbox {
    pub fn new(size: NonZeroUsize) -> Self {
        Self {
            size,
            samples: Vec::with_capacity(size.get()),
        }
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Push a sample into the letterbox.
    /// If this fills the letterbox, returns the samples and clears the letterbox.
    pub fn push(&mut self, sample: Sample) -> Option<Vec<Sample>> {
        debug_assert!(self.samples.len() < self.size.get());

        self.samples.push(sample);

        if self.samples.len() == self.size.get() {
            Some(mem::take(&mut self.samples))
        } else {
            None
        }
    }
}
