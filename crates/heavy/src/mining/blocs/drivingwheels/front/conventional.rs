#[derive(Debug, Clone)]
pub struct ConventionalMiningAxle {
    pub max_load_t: f64,
}

impl ConventionalMiningAxle {
    pub fn new(max_load_t: f64) -> Self {
        Self { max_load_t }
    }
}
