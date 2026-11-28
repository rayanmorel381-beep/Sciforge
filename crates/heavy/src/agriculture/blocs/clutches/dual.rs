#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DualClutchKind {
    Dry,
    Wet,
}

#[derive(Debug, Clone)]
pub struct DualClutch {
    pub kind: DualClutchKind,
    pub max_torque_nm: f64,
}

impl DualClutch {
    pub fn dry(max_torque_nm: f64) -> Self {
        Self { kind: DualClutchKind::Dry, max_torque_nm }
    }

    pub fn wet(max_torque_nm: f64) -> Self {
        Self { kind: DualClutchKind::Wet, max_torque_nm }
    }
}
