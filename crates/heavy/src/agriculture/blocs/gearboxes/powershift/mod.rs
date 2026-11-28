#[derive(Debug, Clone)]
pub struct PowerShiftGearbox {
    pub speeds: u8,
    pub gear_ratios: Vec<f64>,
    pub reverse_ratio: f64,
    pub max_input_torque_nm: f64,
    pub efficiency: f64,
    pub clutch_pack_count: u8,
    pub mass_kg: f64,
}

impl PowerShiftGearbox {
    pub fn new(
        speeds: u8,
        gear_ratios: Vec<f64>,
        reverse_ratio: f64,
        max_input_torque_nm: f64,
        clutch_pack_count: u8,
    ) -> Self {
        let efficiency = (0.97 - (clutch_pack_count as f64) * 0.002).clamp(0.88, 0.97);
        let mass_kg = 75.0 + (speeds as f64) * 7.5 + max_input_torque_nm / 35.0;
        Self {
            speeds,
            gear_ratios,
            reverse_ratio,
            max_input_torque_nm,
            efficiency: (efficiency * 1000.0).round() / 1000.0,
            clutch_pack_count,
            mass_kg: (mass_kg * 10.0).round() / 10.0,
        }
    }
}

pub mod ps12;
pub mod ps16;
pub mod ps18;
pub mod ps24;

pub use ps12::{ps12_compact, ps12_heavy, ps12_utility};
pub use ps16::{ps16_heavy, ps16_rowcrop};
pub use ps18::{ps18_highpower, ps18_xheavy};
pub use ps24::ps24_veryheavy;
