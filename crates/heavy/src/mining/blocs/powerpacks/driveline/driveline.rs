use crate::mining::blocs::differentials::Differential;
use crate::mining::blocs::drivelines::halfshafts::Halfshaft;
use crate::mining::blocs::drivelines::hubs::WheelHub;
use crate::mining::blocs::drivelines::propshafts::Propshaft;
use crate::mining::blocs::drivingwheels::DriveLayout;

#[derive(Debug, Clone)]
pub struct Driveline {
    pub layout: DriveLayout,
    pub rear_differential: Differential,
    pub rear_propshaft: Propshaft,
    pub rear_halfshafts: (Halfshaft, Halfshaft),
    pub rear_hubs: (WheelHub, WheelHub),
}
