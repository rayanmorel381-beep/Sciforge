#[derive(Debug, Clone)]
pub struct TorqueConverterGearbox {
    pub speeds_forward: u8,
    pub speeds_reverse: u8,
    pub stall_torque_ratio: f64,
    pub lockup_speed_kmh: f64,
    pub max_input_torque_nm: f64,
    pub efficiency_at_lockup: f64,
    pub mass_kg: f64,
}

impl TorqueConverterGearbox {
    pub fn new(
        speeds_forward: u8,
        speeds_reverse: u8,
        stall_torque_ratio: f64,
        lockup_speed_kmh: f64,
        max_input_torque_nm: f64,
    ) -> Self {
        let efficiency_at_lockup = 0.92;
        let mass_kg = 120.0 + max_input_torque_nm / 12.0;
        Self {
            speeds_forward,
            speeds_reverse,
            stall_torque_ratio,
            lockup_speed_kmh,
            max_input_torque_nm,
            efficiency_at_lockup,
            mass_kg: (mass_kg * 10.0).round() / 10.0,
        }
    }
}

pub mod grader;
pub mod scraper;
pub mod wheel_loader;

pub use grader::{grader_large, grader_medium, grader_small};
pub use scraper::scraper;
pub use wheel_loader::{wheel_loader_large, wheel_loader_medium, wheel_loader_small, wheel_loader_xlarge};
