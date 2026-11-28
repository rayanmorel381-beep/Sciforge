use crate::port::blocs::differentials::Differential;
use crate::port::blocs::drivelines::halfshafts::Halfshaft;
use crate::port::blocs::drivelines::hubs::WheelHub;
use crate::port::blocs::drivelines::propshafts::Propshaft;
use crate::port::blocs::drivingwheels::DriveLayout;

#[derive(Debug, Clone)]
pub struct Driveline {
    pub layout: DriveLayout,
    pub rear_differential: Differential,
    pub rear_propshaft: Propshaft,
    pub rear_halfshafts: (Halfshaft, Halfshaft),
    pub rear_hubs: (WheelHub, WheelHub),
}
