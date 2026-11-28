use super::DieselSimpleDrive;

pub fn empty_container_handler() -> DieselSimpleDrive { DieselSimpleDrive::new(4, 2, 3.0, 12.0, 900.0) }
pub fn straddle_carrier_d() -> DieselSimpleDrive { DieselSimpleDrive::new(4, 2, 2.8, 8.0, 1400.0) }
