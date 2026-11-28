#[derive(Debug, Clone)]
pub struct FourWheelDrive {
    pub front_axle_max_torque_nm: f64,
    pub rear_axle_max_torque_nm: f64,
    pub articulation_angle_deg: f64,
    pub interaxle_diff_lock: bool,
}

impl FourWheelDrive {
    pub fn articulated(front_axle_max_torque_nm: f64, rear_axle_max_torque_nm: f64) -> Self {
        Self { front_axle_max_torque_nm, rear_axle_max_torque_nm, articulation_angle_deg: 40.0, interaxle_diff_lock: false }
    }
    pub fn rigid_frame(front_axle_max_torque_nm: f64, rear_axle_max_torque_nm: f64) -> Self {
        Self { front_axle_max_torque_nm, rear_axle_max_torque_nm, articulation_angle_deg: 0.0, interaxle_diff_lock: true }
    }
}
