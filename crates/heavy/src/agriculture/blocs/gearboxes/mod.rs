pub mod hydrostatic;
pub mod manual;
pub mod powershift;

pub use hydrostatic::HydrostaticGearbox;
pub use manual::ManualGearbox;
pub use powershift::PowerShiftGearbox;

#[derive(Debug, Clone)]
pub enum Gearbox {
    Manual(ManualGearbox),
    Hydrostatic(HydrostaticGearbox),
    PowerShift(PowerShiftGearbox),
}

impl From<ManualGearbox> for Gearbox {
    fn from(g: ManualGearbox) -> Self { Gearbox::Manual(g) }
}

impl From<HydrostaticGearbox> for Gearbox {
    fn from(g: HydrostaticGearbox) -> Self { Gearbox::Hydrostatic(g) }
}

impl From<PowerShiftGearbox> for Gearbox {
    fn from(g: PowerShiftGearbox) -> Self { Gearbox::PowerShift(g) }
}
