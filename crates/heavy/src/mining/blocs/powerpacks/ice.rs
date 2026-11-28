use crate::components::powertrain::engines::thermals::assemblies::engine::Engine;
use crate::mining::blocs::bellhousings::{self, Bellhousing};
use crate::mining::blocs::clutches::Clutch;
use crate::mining::blocs::gearboxes::{Gearbox, ManualGearbox, TorqueConverterGearbox};
use crate::mining::blocs::gearboxes::direct_drive::ElectricDriveUnit;
use super::driveline::{Driveline, DrivelineSpec};

#[derive(Debug, Clone)]
pub struct IcePowerpack {
    pub engine: Engine,
    pub clutch: Option<Clutch>,
    pub gearbox: Gearbox,
    pub bellhousing: Bellhousing,
    pub driveline: Option<Driveline>,
}

impl IcePowerpack {
    pub fn new(engine: Engine, clutch: Option<Clutch>, gearbox: Gearbox) -> Self {
        let bellhousing = bellhousings::assemble(&engine, clutch.as_ref(), &gearbox);
        Self { engine, clutch, gearbox, bellhousing, driveline: None }
    }

    pub fn with_driveline(mut self, spec: &DrivelineSpec) -> Self {
        self.driveline = Some(super::driveline::assemble(spec));
        self
    }

    pub fn new_manual(engine: Engine, clutch: Clutch, gearbox: ManualGearbox) -> Self {
        Self::new(engine, Some(clutch), Gearbox::Manual(gearbox))
    }

    pub fn new_torque_converter(engine: Engine, gearbox: TorqueConverterGearbox) -> Self {
        Self::new(engine, None, Gearbox::TorqueConverter(gearbox))
    }

    pub fn new_electric_drive(engine: Engine, gearbox: ElectricDriveUnit) -> Self {
        Self::new(engine, None, Gearbox::ElectricDrive(gearbox))
    }
}
