#[derive(Debug, Clone)]
pub struct ArticulatedFwd {
    pub front_axle_max_torque_nm: f64,
    pub rear_axle_max_torque_nm: f64,
    pub track_mm: f64,
    pub articulation_angle_deg: f64,
    pub front_diff_lock: bool,
    pub rear_diff_lock: bool,
}

impl ArticulatedFwd {
    pub fn new(front_axle_max_torque_nm: f64, rear_axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { front_axle_max_torque_nm, rear_axle_max_torque_nm, track_mm, articulation_angle_deg: 40.0, front_diff_lock: false, rear_diff_lock: false }
    }

    pub fn with_diff_locks(front_axle_max_torque_nm: f64, rear_axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { front_axle_max_torque_nm, rear_axle_max_torque_nm, track_mm, articulation_angle_deg: 40.0, front_diff_lock: true, rear_diff_lock: true }
    }

    pub fn high_clearance(front_axle_max_torque_nm: f64, rear_axle_max_torque_nm: f64, track_mm: f64) -> Self {
        Self { front_axle_max_torque_nm, rear_axle_max_torque_nm, track_mm, articulation_angle_deg: 45.0, front_diff_lock: true, rear_diff_lock: true }
    }
}
