#[derive(Debug, Clone)]
pub struct ElectricDirectDrive {
    pub motor_count: u8,
    pub per_motor_rated_kw: f64,
    pub per_motor_peak_torque_nm: f64,
    pub battery_kwh: f64,
    pub regenerative_braking: bool,
    pub operating_voltage_v: f64,
    pub mass_kg: f64,
}

impl ElectricDirectDrive {
    pub fn new(
        motor_count: u8,
        per_motor_rated_kw: f64,
        per_motor_peak_torque_nm: f64,
        battery_kwh: f64,
        operating_voltage_v: f64,
    ) -> Self {
        let mass_kg = 60.0 + (per_motor_rated_kw * motor_count as f64) * 0.4 + battery_kwh * 0.8;
        Self {
            motor_count,
            per_motor_rated_kw,
            per_motor_peak_torque_nm,
            battery_kwh,
            regenerative_braking: true,
            operating_voltage_v,
            mass_kg: (mass_kg * 10.0).round() / 10.0,
        }
    }
}

pub mod handlers;
pub mod reach_stacker;
pub mod terminal_tractor;

pub use handlers::{empty_handler_e, straddle_carrier_e};
pub use reach_stacker::reach_stacker_e;
pub use terminal_tractor::terminal_tractor_e;
