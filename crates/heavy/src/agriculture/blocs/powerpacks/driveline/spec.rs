use crate::agriculture::blocs::drivelines::hubs::WheelBoltPattern;
use crate::agriculture::blocs::drivingwheels::DriveLayout;
use super::pto::PtoSpeed;

#[derive(Debug, Clone)]
pub struct DrivelineSpec {
    pub layout: DriveLayout,
    pub input_torque_nm: f64,
    pub rear_track_mm: f64,
    pub wheelbase_mm: f64,
    pub bolt_pattern: WheelBoltPattern,
    pub rear_drive_pinion_teeth: u16,
    pub rear_ring_gear_teeth: u16,
    pub rear_spider_gear_count: u8,
    pub rear_spider_gear_teeth: u16,
    pub rear_side_gear_teeth: u16,
    pub pto: Option<PtoSpeed>,
}
