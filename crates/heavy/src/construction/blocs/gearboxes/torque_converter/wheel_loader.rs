use super::TorqueConverterGearbox;

pub fn wheel_loader_small() -> TorqueConverterGearbox { TorqueConverterGearbox::new(4, 3, 3.2, 12.0, 800.0) }
pub fn wheel_loader_medium() -> TorqueConverterGearbox { TorqueConverterGearbox::new(4, 3, 3.0, 14.0, 1200.0) }
pub fn wheel_loader_large() -> TorqueConverterGearbox { TorqueConverterGearbox::new(4, 4, 2.8, 15.0, 1800.0) }
pub fn wheel_loader_xlarge() -> TorqueConverterGearbox { TorqueConverterGearbox::new(4, 4, 2.7, 16.0, 2500.0) }
