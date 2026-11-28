#[derive(Debug, Clone)]
pub struct DieselSimpleDrive {
    pub speeds_forward: u8,
    pub speeds_reverse: u8,
    pub stall_torque_ratio: f64,
    pub lockup_speed_kmh: f64,
    pub max_input_torque_nm: f64,
    pub efficiency_at_lockup: f64,
    pub mass_kg: f64,
}

impl DieselSimpleDrive {
    pub fn new(
        speeds_forward: u8,
        speeds_reverse: u8,
        stall_torque_ratio: f64,
        lockup_speed_kmh: f64,
        max_input_torque_nm: f64,
    ) -> Self {
        let efficiency_at_lockup = 0.90;
        let mass_kg = 90.0 + max_input_torque_nm / 14.0;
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

pub mod handlers;
pub mod reach_stacker;
pub mod terminal_tractor;

pub use handlers::{empty_container_handler, straddle_carrier_d};
pub use reach_stacker::reach_stacker_d;
pub use terminal_tractor::terminal_tractor;
