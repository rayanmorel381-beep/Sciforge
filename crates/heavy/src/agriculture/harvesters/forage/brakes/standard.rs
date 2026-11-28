use crate::components::brakes::{BrakePad, Caliper, Rotor};

#[derive(Debug, Clone)]
pub struct BrakeKit {
    pub rotor: Rotor,
    pub caliper: Caliper,
    pub pad: BrakePad,
}

pub fn front() -> BrakeKit {
    BrakeKit {
        rotor: Rotor::cast_iron(380.0, 28.0, false),
        caliper: Caliper::sliding(60.0),
        pad: BrakePad::semi_metallic(),
    }
}

pub fn rear() -> BrakeKit {
    BrakeKit {
        rotor: Rotor::cast_iron(350.0, 25.0, false),
        caliper: Caliper::sliding(55.0),
        pad: BrakePad::semi_metallic(),
    }
}
