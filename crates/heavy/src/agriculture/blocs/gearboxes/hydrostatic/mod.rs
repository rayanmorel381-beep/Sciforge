#[derive(Debug, Clone)]
pub struct HydrostaticGearbox {
    pub pump_displacement_cc_rev: f64,
    pub motor_displacement_cc_rev: f64,
    pub max_pressure_bar: f64,
    pub efficiency: f64,
    pub max_output_torque_nm: f64,
    pub max_output_speed_rpm: f64,
    pub continuous_power_kw: f64,
    pub mass_kg: f64,
}

impl HydrostaticGearbox {
    pub fn new(pump_displacement_cc_rev: f64, motor_displacement_cc_rev: f64, max_pressure_bar: f64) -> Self {
        let efficiency = 0.85;
        let pressure_pa = max_pressure_bar * 1.0e5;
        let motor_disp_m3_rev = motor_displacement_cc_rev / 1.0e6;
        let max_output_torque_nm = motor_disp_m3_rev * pressure_pa * efficiency / (2.0 * std::f64::consts::PI);
        let pump_flow_m3_min = pump_displacement_cc_rev * 2200.0 / 1.0e6;
        let continuous_power_kw = pump_flow_m3_min * pressure_pa * efficiency / 60.0 / 1000.0;
        let max_output_speed_rpm = pump_flow_m3_min * 1.0e6 / motor_displacement_cc_rev;
        let mass_kg = 30.0 + (pump_displacement_cc_rev + motor_displacement_cc_rev) * 0.35;
        Self {
            pump_displacement_cc_rev,
            motor_displacement_cc_rev,
            max_pressure_bar,
            efficiency,
            max_output_torque_nm: (max_output_torque_nm * 10.0).round() / 10.0,
            max_output_speed_rpm: (max_output_speed_rpm * 10.0).round() / 10.0,
            continuous_power_kw: (continuous_power_kw * 10.0).round() / 10.0,
            mass_kg: (mass_kg * 10.0).round() / 10.0,
        }
    }
}

pub mod compact;
pub mod highpower;
pub mod rowcrop;
pub mod utility;

pub use compact::{compact_40kw, compact_55kw, compact_70kw};
pub use highpower::{highpower_280kw, highpower_320kw};
pub use rowcrop::{rowcrop_160kw, rowcrop_200kw, rowcrop_240kw};
pub use utility::{utility_110kw, utility_135kw, utility_90kw};
