#[derive(Debug, Clone)]
pub struct SingleRearAxle {
    pub axle_max_torque_nm: f64,
    pub capacity_t: f64,
    pub diff_lock: bool,
}

impl SingleRearAxle {
    pub fn new(axle_max_torque_nm: f64, capacity_t: f64) -> Self {
        Self { axle_max_torque_nm, capacity_t, diff_lock: false }
    }
}
