#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MfwdEngagement {
    Manual,
    Automatic,
}

#[derive(Debug, Clone)]
pub struct Mfwd {
    pub front_axle_max_torque_nm: f64,
    pub engagement: MfwdEngagement,
    pub front_to_rear_speed_ratio: f64,
    pub diff_lock: bool,
}

impl Mfwd {
    pub fn manual(front_axle_max_torque_nm: f64) -> Self {
        Self { front_axle_max_torque_nm, engagement: MfwdEngagement::Manual, front_to_rear_speed_ratio: 1.16, diff_lock: false }
    }

    pub fn manual_with_diff_lock(front_axle_max_torque_nm: f64) -> Self {
        Self { front_axle_max_torque_nm, engagement: MfwdEngagement::Manual, front_to_rear_speed_ratio: 1.16, diff_lock: true }
    }

    pub fn automatic(front_axle_max_torque_nm: f64) -> Self {
        Self { front_axle_max_torque_nm, engagement: MfwdEngagement::Automatic, front_to_rear_speed_ratio: 1.18, diff_lock: false }
    }

    pub fn automatic_with_diff_lock(front_axle_max_torque_nm: f64) -> Self {
        Self { front_axle_max_torque_nm, engagement: MfwdEngagement::Automatic, front_to_rear_speed_ratio: 1.18, diff_lock: true }
    }
}
