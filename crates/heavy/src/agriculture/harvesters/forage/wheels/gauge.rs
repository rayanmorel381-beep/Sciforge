use crate::components::wheels::{OffRoadTire, Rim, SteelRim, Tire};

const BOLT_PATTERN: &str = "8x275";
const CENTER_BORE_MM: f64 = 220.0;

pub fn rims() -> Vec<Rim> {
    vec![
        Rim::Steel(SteelRim::rolled(28, 9.0, BOLT_PATTERN, CENTER_BORE_MM, 32.0)),
        Rim::Steel(SteelRim::rolled(30, 9.0, BOLT_PATTERN, CENTER_BORE_MM, 34.0)),
    ]
}

pub fn tires() -> Vec<Tire> {
    vec![
        Tire::OffRoad(OffRoadTire::all_terrain(400, 70, 28, 142)),
        Tire::OffRoad(OffRoadTire::all_terrain(420, 65, 30, 148)),
    ]
}
