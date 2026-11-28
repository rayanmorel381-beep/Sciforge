use super::ElectricDirectDrive;

pub fn straddle_carrier_e() -> ElectricDirectDrive { ElectricDirectDrive::new(4, 120.0, 8000.0, 200.0, 650.0) }
pub fn empty_handler_e() -> ElectricDirectDrive { ElectricDirectDrive::new(1, 90.0, 5000.0, 100.0, 500.0) }
