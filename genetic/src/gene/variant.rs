/// A task that has multiple implementations, of which one is selected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub variant: i32,
}

impl Variant {
    pub fn rand(variants: &[i32]) -> Self {
        Self {
            variant: rand::random_range(0..variants.len() as i32),
        }
    }

    pub fn lerp(variants: &[i32], t: f32) -> Self {
        let index = (t * (variants.len() - 1) as f32).round() as usize;
        Self {
            variant: variants[index],
        }
    }

    pub fn get_variant(&self) -> i32 {
        self.variant
    }
}
