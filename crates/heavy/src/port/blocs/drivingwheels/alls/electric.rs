#[derive(Debug, Clone)]
pub struct PortElectricDrive {
    pub motor_count: u8,
    pub per_motor_rated_kw: f64,
    pub total_max_torque_nm: f64,
    pub regenerative_braking: bool,
}

impl PortElectricDrive {
    pub fn new(motor_count: u8, per_motor_rated_kw: f64, total_max_torque_nm: f64) -> Self {
        Self { motor_count, per_motor_rated_kw, total_max_torque_nm, regenerative_braking: true }
    }
    pub fn terminal_tractor_e() -> Self { Self::new(1, 150.0, 8000.0) }
    pub fn reach_stacker_e() -> Self { Self::new(2, 200.0, 14000.0) }
    pub fn straddle_carrier_e() -> Self { Self::new(4, 120.0, 10000.0) }
}
