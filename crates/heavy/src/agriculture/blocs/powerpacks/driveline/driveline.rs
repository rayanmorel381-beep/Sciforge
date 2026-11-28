use crate::agriculture::blocs::differentials::Differential;
use crate::agriculture::blocs::drivelines::halfshafts::Halfshaft;
use crate::agriculture::blocs::drivelines::hubs::WheelHub;
use crate::agriculture::blocs::drivelines::propshafts::Propshaft;
use crate::agriculture::blocs::drivingwheels::DriveLayout;
use super::pto::PtoSpeed;

#[derive(Debug, Clone)]
pub struct Driveline {
    pub layout: DriveLayout,
    pub rear_differential: Differential,
    pub rear_propshaft: Propshaft,
    pub rear_halfshafts: (Halfshaft, Halfshaft),
    pub rear_hubs: (WheelHub, WheelHub),
    pub front_propshaft: Option<Propshaft>,
    pub pto: Option<PtoSpeed>,
}
