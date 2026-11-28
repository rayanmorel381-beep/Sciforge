use super::TorqueConverterGearbox;

pub fn grader_small() -> TorqueConverterGearbox { TorqueConverterGearbox::new(6, 3, 3.0, 12.0, 600.0) }
pub fn grader_medium() -> TorqueConverterGearbox { TorqueConverterGearbox::new(6, 3, 3.0, 13.0, 900.0) }
pub fn grader_large() -> TorqueConverterGearbox { TorqueConverterGearbox::new(8, 4, 2.8, 14.0, 1400.0) }
