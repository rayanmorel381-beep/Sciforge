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
        let efficiency_at_lockup = 0.91;
        let mass_kg = 160.0 + max_input_torque_nm / 10.0;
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

pub mod drill;
pub mod haul;
pub mod shovel;

pub use drill::drill_carrier;
pub use haul::{haul_large, haul_medium, haul_small};
pub use shovel::shovel_crawler;
