pub enum ForageBrakeType {
    WetDisc,
    DryDisc,
}

pub struct ForageBrake {
    pub brake_type: ForageBrakeType,
    pub max_braking_force_n: f64,
    pub parking_brake: bool,
}

impl ForageBrake {
    pub fn wet_disc(max_braking_force_n: f64) -> Self {
        Self { brake_type: ForageBrakeType::WetDisc, max_braking_force_n, parking_brake: true }
    }

    pub fn dry_disc(max_braking_force_n: f64) -> Self {
        Self { brake_type: ForageBrakeType::DryDisc, max_braking_force_n, parking_brake: true }
    }
}
