#[derive(Debug, Clone)]
pub struct SpiralMiningAxle {
    pub axle_max_torque_nm: f64,
    pub axle_rating_t: f64,
    pub inboard_disc_brakes: bool,
}

impl SpiralMiningAxle {
    pub fn new(axle_max_torque_nm: f64, axle_rating_t: f64) -> Self {
        Self { axle_max_torque_nm, axle_rating_t, inboard_disc_brakes: false }
    }
}
