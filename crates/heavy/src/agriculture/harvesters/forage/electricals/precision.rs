use crate::components::electrical::{Alternator, Ecu, EcuRole, FuseBox, Starter, VehicleBattery};

#[derive(Debug, Clone)]
pub struct ElectricalKit {
    pub battery: VehicleBattery,
    pub alternator: Alternator,
    pub starter: Starter,
    pub fuse_box: FuseBox,
    pub ecus: Vec<Ecu>,
}

pub fn entry() -> ElectricalKit {
    ElectricalKit {
        battery: VehicleBattery::heavy_duty_24v(200.0, 1200),
        alternator: Alternator::heavy_duty(200),
        starter: Starter::conventional(5.5),
        fuse_box: FuseBox::smart(80, 16),
        ecus: vec![
            Ecu::for_role(EcuRole::Ecm),
            Ecu::for_role(EcuRole::Bcm),
            Ecu::for_role(EcuRole::AbsEsc),
            Ecu::for_role(EcuRole::InstrumentCluster),
            Ecu::for_role(EcuRole::Telematics),
            Ecu::for_role(EcuRole::CentralGateway),
        ],
    }
}
