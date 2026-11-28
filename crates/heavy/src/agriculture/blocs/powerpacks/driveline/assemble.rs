use crate::agriculture::blocs::differentials::{Differential, OpenDifferential};
use crate::agriculture::blocs::drivelines::halfshafts::{self, CvJointKind, HalfshaftKind};
use crate::agriculture::blocs::drivelines::hubs::{self, HubKind};
use crate::agriculture::blocs::drivelines::propshafts::{self, PropshaftKind};
use crate::agriculture::blocs::drivingwheels::DriveLayout;
use super::driveline::Driveline;
use super::spec::DrivelineSpec;

pub fn assemble(spec: &DrivelineSpec) -> Driveline {
    let rear_propshaft = propshafts::assemble(
        PropshaftKind::TwoPieceWithCenterBearing,
        spec.wheelbase_mm * 0.70,
        spec.input_torque_nm * 1.15,
        800.0,
    );
    let final_ratio = spec.rear_ring_gear_teeth as f64 / spec.rear_drive_pinion_teeth as f64;
    let ring_diam_mm = spec.rear_ring_gear_teeth as f64 * 6.0;
    let rear_diff = OpenDifferential {
        ring_gear_diameter_mm: ring_diam_mm,
        final_drive_ratio: final_ratio,
        drive_pinion_teeth: spec.rear_drive_pinion_teeth,
        ring_gear_teeth: spec.rear_ring_gear_teeth,
        spider_gear_count: spec.rear_spider_gear_count,
        spider_gear_teeth: spec.rear_spider_gear_teeth,
        side_gear_teeth: spec.rear_side_gear_teeth,
    };
    let halfshaft_len = spec.rear_track_mm / 2.2;
    let hs = halfshafts::assemble(
        HalfshaftKind::SolidSteel,
        halfshaft_len,
        spec.input_torque_nm * 0.52,
        CvJointKind::BallRzeppa,
        CvJointKind::BallRzeppa,
    );
    let hub = hubs::assemble(HubKind::LiveAxle, spec.bolt_pattern, 80000.0, spec.input_torque_nm * 0.52, spec.input_torque_nm * 0.52);
    let front_propshaft = match &spec.layout {
        DriveLayout::Mfwd(_) | DriveLayout::Articulated(_) => Some(propshafts::assemble(
            PropshaftKind::SinglePiece,
            spec.wheelbase_mm * 0.55,
            spec.input_torque_nm * 0.30,
            1000.0,
        )),
        DriveLayout::Rwd(_) => None,
    };
    Driveline {
        layout: spec.layout.clone(),
        rear_differential: Differential::Open(rear_diff),
        rear_propshaft,
        rear_halfshafts: (hs, hs),
        rear_hubs: (hub, hub),
        front_propshaft,
        pto: spec.pto,
    }
}
