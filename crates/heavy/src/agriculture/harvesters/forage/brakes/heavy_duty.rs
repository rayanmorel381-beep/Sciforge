use crate::components::brakes::{BrakePad, Caliper, Rotor};

#[derive(Debug, Clone)]
pub struct BrakeKit {
    pub rotor: Rotor,
    pub caliper: Caliper,
    pub pad: BrakePad,
}

pub fn front() -> BrakeKit {
    BrakeKit {
        rotor: Rotor::cast_iron(420.0, 32.0, true),
        caliper: Caliper::fixed(2, 65.0),
        pad: BrakePad::semi_metallic(),
    }
}

pub fn rear() -> BrakeKit {
    BrakeKit {
        rotor: Rotor::cast_iron(390.0, 30.0, true),
        caliper: Caliper::fixed(2, 60.0),
        pad: BrakePad::semi_metallic(),
    }
}
