use crate::components::brakes::disc::{Caliper, Rotor};

#[derive(Debug, Clone)]
pub struct BrakeKit {
    pub rear_rotor: Rotor,
    pub rear_caliper: Caliper,
    pub parking_brake: bool,
    pub trailer_brake_valve: bool,
}

pub fn standard() -> BrakeKit {
    BrakeKit {
        rear_rotor: Rotor::cast_iron(340.0, 22.0, true),
        rear_caliper: Caliper::fixed(4, 44.0),
        parking_brake: true,
        trailer_brake_valve: true,
    }
}

pub fn all() -> Vec<BrakeKit> {
    vec![standard()]
}
