pub enum ForageSteeringType {
    Conventional,
    ArticulatedFrame,
}

pub struct ForageSteering {
    pub steering_type: ForageSteeringType,
    pub max_lock_angle_deg: u8,
    pub power_steering: bool,
}

impl ForageSteering {
    pub fn conventional() -> Self {
        Self { steering_type: ForageSteeringType::Conventional, max_lock_angle_deg: 40, power_steering: true }
    }

    pub fn articulated() -> Self {
        Self { steering_type: ForageSteeringType::ArticulatedFrame, max_lock_angle_deg: 30, power_steering: true }
    }
}
