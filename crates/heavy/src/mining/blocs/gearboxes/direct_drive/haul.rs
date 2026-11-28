use super::ElectricDriveUnit;

pub fn haul_100t() -> ElectricDriveUnit { ElectricDriveUnit::new(2, 450.0, 22000.0, 1200.0, 55.0) }
pub fn haul_180t() -> ElectricDriveUnit { ElectricDriveUnit::new(2, 750.0, 35000.0, 1500.0, 50.0) }
pub fn haul_250t() -> ElectricDriveUnit { ElectricDriveUnit::new(2, 1100.0, 52000.0, 1500.0, 45.0) }
pub fn haul_360t() -> ElectricDriveUnit { ElectricDriveUnit::new(2, 1750.0, 78000.0, 1800.0, 42.0) }
pub fn haul_450t() -> ElectricDriveUnit { ElectricDriveUnit::new(2, 2200.0, 98000.0, 2000.0, 40.0) }
