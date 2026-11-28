#[derive(Debug, Clone)]
pub struct ArticulatedFrontAxle {
    pub max_load_t: f64,
}

impl ArticulatedFrontAxle {
    pub fn new(max_load_t: f64) -> Self {
        Self { max_load_t }
    }
}
