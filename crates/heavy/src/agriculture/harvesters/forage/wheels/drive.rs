use crate::components::wheels::{OffRoadTire, Rim, SteelRim, Tire};

const BOLT_PATTERN: &str = "10x335";
const CENTER_BORE_MM: f64 = 281.0;

pub fn rims() -> Vec<Rim> {
    vec![
        Rim::Steel(SteelRim::rolled(38, 14.0, BOLT_PATTERN, CENTER_BORE_MM, 62.0)),
        Rim::Steel(SteelRim::rolled(42, 14.0, BOLT_PATTERN, CENTER_BORE_MM, 68.0)),
    ]
}

pub fn tires() -> Vec<Tire> {
    vec![
        Tire::OffRoad(OffRoadTire::mud_terrain(650, 65, 38, 175)),
        Tire::OffRoad(OffRoadTire::mud_terrain(710, 70, 42, 182)),
    ]
}
