#[derive(Debug, Clone)]
pub struct ElectricDriveUnit {
    pub motor_count: u8,
    pub per_motor_peak_kw: f64,
    pub per_motor_peak_torque_nm: f64,
    pub operating_voltage_v: f64,
    pub max_ground_speed_kmh: f64,
    pub dynamic_braking: bool,
    pub mass_kg: f64,
}

impl ElectricDriveUnit {
    pub fn new(
        motor_count: u8,
        per_motor_peak_kw: f64,
        per_motor_peak_torque_nm: f64,
        operating_voltage_v: f64,
        max_ground_speed_kmh: f64,
    ) -> Self {
        let mass_kg = 800.0 + (per_motor_peak_kw * motor_count as f64) * 0.6;
        Self {
            motor_count,
            per_motor_peak_kw,
            per_motor_peak_torque_nm,
            operating_voltage_v,
            max_ground_speed_kmh,
            dynamic_braking: true,
            mass_kg: (mass_kg * 10.0).round() / 10.0,
        }
    }
}

pub mod haul;

pub use haul::{haul_100t, haul_180t, haul_250t, haul_360t, haul_450t};
