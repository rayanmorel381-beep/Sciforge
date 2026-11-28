pub mod diesel_simple;
pub mod electric_direct;
pub mod manual;

pub use diesel_simple::DieselSimpleDrive;
pub use electric_direct::ElectricDirectDrive;
pub use manual::ManualGearbox;

#[derive(Debug, Clone)]
pub enum Gearbox {
    Manual(ManualGearbox),
    DieselSimple(DieselSimpleDrive),
    ElectricDirect(ElectricDirectDrive),
}

impl From<ManualGearbox> for Gearbox {
    fn from(g: ManualGearbox) -> Self { Gearbox::Manual(g) }
}

impl From<DieselSimpleDrive> for Gearbox {
    fn from(g: DieselSimpleDrive) -> Self { Gearbox::DieselSimple(g) }
}

impl From<ElectricDirectDrive> for Gearbox {
    fn from(g: ElectricDirectDrive) -> Self { Gearbox::ElectricDirect(g) }
}
