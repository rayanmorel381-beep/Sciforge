#[derive(Debug, Clone)]
pub struct PortFrontSteering {
    pub steering_cylinder_count: u8,
    pub max_lock_angle_deg: f64,
    pub axle_load_t: f64,
}

impl PortFrontSteering {
    pub fn terminal_tractor() -> Self { Self { steering_cylinder_count: 2, max_lock_angle_deg: 60.0, axle_load_t: 15.0 } }
    pub fn reach_stacker() -> Self { Self { steering_cylinder_count: 2, max_lock_angle_deg: 45.0, axle_load_t: 35.0 } }
    pub fn straddle_carrier() -> Self { Self { steering_cylinder_count: 4, max_lock_angle_deg: 30.0, axle_load_t: 20.0 } }
}
