use super::Gene;

/// One of a set of options that have no meaningful order, such as algorithm variants.
#[derive(Clone, Debug)]
pub struct Choice<T> {
    options: Vec<T>,
}

impl<T> Choice<T> {
    pub fn new(options: Vec<T>) -> Self {
        assert!(!options.is_empty(), "a choice needs at least one option");
        Self { options }
    }

    pub fn fixed(value: T) -> Self {
        Self::new(vec![value])
    }
}

impl<T: Copy + PartialEq> Gene for Choice<T> {
    type Value = T;

    fn random(&self) -> T {
        self.options[rand::random_range(0..self.options.len())]
    }

    /// Cycle through the options, instead of dividing them into consecutive blocks. Otherwise each
    /// option would only be tried in combination with a small range of the other genes' values.
    fn spread(&self, index: usize, _count: usize) -> T {
        self.options[index % self.options.len()]
    }

    /// Options cannot be blended, so take the one from the most influential parent.
    fn crossover(&self, a: T, b: T, weight: f32) -> T {
        if weight >= 0.5 { a } else { b }
    }

    /// Pick a random option, with probability `strength`.
    fn mutate(&self, value: T, strength: f32) -> T {
        if rand::random_bool(strength as f64) {
            self.random()
        } else {
            value
        }
    }

    fn distance(&self, a: T, b: T) -> f32 {
        if a == b { 0.0 } else { 1.0 }
    }
}
