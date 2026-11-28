use crate::components::fuel::{FuelTank, FuelType};

#[derive(Debug, Clone)]
pub struct FuelKit {
    pub tank: FuelTank,
    pub fuel_type: FuelType,
}

pub fn entry() -> FuelKit {
    FuelKit {
        tank: FuelTank::standard(FuelType::Diesel, 600.0),
        fuel_type: FuelType::Diesel,
    }
}
