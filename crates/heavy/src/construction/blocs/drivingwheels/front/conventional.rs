#[derive(Debug, Clone)]
pub struct ConventionalFrontAxle {
    pub max_load_t: f64,
    pub toe_adjustable: bool,
}

impl ConventionalFrontAxle {
    pub fn new(max_load_t: f64) -> Self {
        Self { max_load_t, toe_adjustable: true }
    }
}
