use crate::components::fuel::{FuelTank, FuelType};

#[derive(Debug, Clone)]
pub struct FuelKit {
    pub tank: FuelTank,
    pub def_tank_liters: f64,
}

pub fn standard() -> FuelKit {
    FuelKit {
        tank: FuelTank::standard(FuelType::Diesel, 220.0),
        def_tank_liters: 25.0,
    }
}

pub fn all() -> Vec<FuelKit> {
    vec![standard()]
}
