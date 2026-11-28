use crate::mining::blocs::differentials::{Differential, OpenDifferential};
use crate::mining::blocs::drivelines::halfshafts::{self, CvJointKind, HalfshaftKind};
use crate::mining::blocs::drivelines::hubs::{self, HubKind};
use crate::mining::blocs::drivelines::propshafts::{self, PropshaftKind};
use super::driveline::Driveline;
use super::spec::DrivelineSpec;

pub fn assemble(spec: &DrivelineSpec) -> Driveline {
    let rear_propshaft = propshafts::assemble(
        PropshaftKind::TwoPieceWithCenterBearing,
        spec.wheelbase_mm * 0.65,
        spec.input_torque_nm * 1.20,
        600.0,
    );
    let final_ratio = spec.rear_ring_gear_teeth as f64 / spec.rear_drive_pinion_teeth as f64;
    let ring_diam_mm = spec.rear_ring_gear_teeth as f64 * 7.0;
    let rear_diff = OpenDifferential {
        ring_gear_diameter_mm: ring_diam_mm,
        final_drive_ratio: final_ratio,
        drive_pinion_teeth: spec.rear_drive_pinion_teeth,
        ring_gear_teeth: spec.rear_ring_gear_teeth,
        spider_gear_count: spec.rear_spider_gear_count,
        spider_gear_teeth: spec.rear_spider_gear_teeth,
        side_gear_teeth: spec.rear_side_gear_teeth,
    };
    let halfshaft_len = spec.rear_track_mm / 2.1;
    let hs = halfshafts::assemble(
        HalfshaftKind::HollowSteel,
        halfshaft_len,
        spec.input_torque_nm * 0.55,
        CvJointKind::BallRzeppa,
        CvJointKind::BallRzeppa,
    );
    let hub = hubs::assemble(
        HubKind::LiveAxle,
        spec.bolt_pattern,
        200000.0,
        spec.input_torque_nm * 0.55,
        spec.input_torque_nm * 0.55,
    );
    Driveline {
        layout: spec.layout.clone(),
        rear_differential: Differential::Open(rear_diff),
        rear_propshaft,
        rear_halfshafts: (hs, hs),
        rear_hubs: (hub, hub),
    }
}
