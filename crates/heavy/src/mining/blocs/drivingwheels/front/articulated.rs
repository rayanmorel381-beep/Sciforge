#[derive(Debug, Clone)]
pub struct ArticulatedMiningAxle {
    pub max_load_t: f64,
}

impl ArticulatedMiningAxle {
    pub fn new(max_load_t: f64) -> Self {
        Self { max_load_t }
    }
}
