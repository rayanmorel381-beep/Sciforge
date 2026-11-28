use super::TorqueConverterGearbox;

pub fn haul_small() -> TorqueConverterGearbox { TorqueConverterGearbox::new(6, 2, 2.8, 18.0, 2400.0) }
pub fn haul_medium() -> TorqueConverterGearbox { TorqueConverterGearbox::new(6, 2, 2.7, 20.0, 3500.0) }
pub fn haul_large() -> TorqueConverterGearbox { TorqueConverterGearbox::new(7, 2, 2.6, 22.0, 5000.0) }
