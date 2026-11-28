use crate::components::safety::Seatbelt;

#[derive(Debug, Clone)]
pub struct SafetyKit {
    pub operator_belt: Seatbelt,
    pub rops: bool,
    pub fops: bool,
    pub cab_pressurization_filter_class: u8,
}

pub fn standard() -> SafetyKit {
    SafetyKit {
        operator_belt: Seatbelt::three_point(),
        rops: true,
        fops: true,
        cab_pressurization_filter_class: 4,
    }
}

pub fn all() -> Vec<SafetyKit> {
    vec![standard()]
}
