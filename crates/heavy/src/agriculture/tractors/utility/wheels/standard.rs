use crate::components::wheels::{
    rims::{Rim, SteelRim},
    tires::{OffRoadTire, Tire},
};

#[derive(Debug, Clone)]
pub struct WheelKit {
    pub rear_rim: Rim,
    pub front_rim: Rim,
    pub rear_tire: Tire,
    pub front_tire: Tire,
    pub dual_rear: bool,
}

pub fn standard() -> WheelKit {
    WheelKit {
        rear_rim: Rim::Steel(SteelRim::rolled(38, 16.0, "6x139.7", 220.5, 95.0)),
        front_rim: Rim::Steel(SteelRim::rolled(28, 13.0, "6x139.7", 220.5, 62.0)),
        rear_tire: Tire::OffRoad(OffRoadTire::all_terrain(520, 85, 38, 160)),
        front_tire: Tire::OffRoad(OffRoadTire::all_terrain(420, 85, 28, 150)),
        dual_rear: false,
    }
}

pub fn all() -> Vec<WheelKit> {
    vec![standard()]
}
