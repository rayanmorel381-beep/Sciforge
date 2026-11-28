#[derive(Debug, Clone)]
pub struct ElectricRearDrive {
    pub wheel_motor_count: u8,
    pub per_wheel_motor_kw: f64,
    pub total_max_torque_nm: f64,
    pub rim_diameter_in: f64,
    pub dynamic_braking: bool,
}

impl ElectricRearDrive {
    pub fn new(wheel_motor_count: u8, per_wheel_motor_kw: f64, total_max_torque_nm: f64, rim_diameter_in: f64) -> Self {
        Self { wheel_motor_count, per_wheel_motor_kw, total_max_torque_nm, rim_diameter_in, dynamic_braking: true }
    }
    pub fn haul_180t() -> Self { Self::new(2, 750.0, 350000.0, 57.0) }
    pub fn haul_250t() -> Self { Self::new(2, 1100.0, 520000.0, 63.0) }
    pub fn haul_360t() -> Self { Self::new(2, 1750.0, 780000.0, 63.0) }
    pub fn haul_450t() -> Self { Self::new(2, 2200.0, 980000.0, 63.0) }
}
