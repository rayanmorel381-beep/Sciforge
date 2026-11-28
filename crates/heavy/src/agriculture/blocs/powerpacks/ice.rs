use crate::components::powertrain::engines::thermals::assemblies::engine::Engine;
use crate::agriculture::blocs::bellhousings::{self, Bellhousing};
use crate::agriculture::blocs::clutches::Clutch;
use crate::agriculture::blocs::gearboxes::{Gearbox, HydrostaticGearbox, ManualGearbox, PowerShiftGearbox};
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

    pub fn new_hydrostatic(engine: Engine, gearbox: HydrostaticGearbox) -> Self {
        Self::new(engine, None, Gearbox::Hydrostatic(gearbox))
    }

    pub fn new_powershift(engine: Engine, gearbox: PowerShiftGearbox) -> Self {
        Self::new(engine, None, Gearbox::PowerShift(gearbox))
    }
}
