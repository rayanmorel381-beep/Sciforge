#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TractorDiffType {
    Open,
    Locked,
    LimitedSlip,
}

#[derive(Debug, Clone)]
pub struct TractorRearAxle {
    pub axle_max_torque_nm: f64,
    pub track_mm: f64,
    pub diff_type: TractorDiffType,
    pub pto_enabled: bool,
}

impl TractorRearAxle {
    pub fn open(axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { axle_max_torque_nm, track_mm, diff_type: TractorDiffType::Open, pto_enabled: false }
    }

    pub fn with_diff_lock(axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { axle_max_torque_nm, track_mm, diff_type: TractorDiffType::Locked, pto_enabled: false }
    }

    pub fn with_pto(axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { axle_max_torque_nm, track_mm, diff_type: TractorDiffType::Locked, pto_enabled: true }
    }

    pub fn full(axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { axle_max_torque_nm, track_mm, diff_type: TractorDiffType::LimitedSlip, pto_enabled: true }
    }
}
