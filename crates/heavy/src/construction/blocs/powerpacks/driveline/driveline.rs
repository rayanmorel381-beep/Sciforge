use crate::construction::blocs::differentials::Differential;
use crate::construction::blocs::drivelines::halfshafts::Halfshaft;
use crate::construction::blocs::drivelines::hubs::WheelHub;
use crate::construction::blocs::drivelines::propshafts::Propshaft;
use crate::construction::blocs::drivingwheels::DriveLayout;

#[derive(Debug, Clone)]
pub struct Driveline {
    pub layout: DriveLayout,
    pub rear_differential: Differential,
    pub rear_propshaft: Propshaft,
    pub rear_halfshafts: (Halfshaft, Halfshaft),
    pub rear_hubs: (WheelHub, WheelHub),
    pub front_propshaft: Option<Propshaft>,
}
