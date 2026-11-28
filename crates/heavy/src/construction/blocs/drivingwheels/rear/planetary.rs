#[derive(Debug, Clone)]
pub struct PlanetaryRearAxle {
    pub axle_max_torque_nm: f64,
    pub track_mm: f64,
    pub diff_lock: bool,
}

impl PlanetaryRearAxle {
    pub fn new(axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { axle_max_torque_nm, track_mm, diff_lock: true }
    }
}
