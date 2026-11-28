pub mod direct_drive;
pub mod manual;
pub mod torque_converter;

pub use direct_drive::ElectricDriveUnit;
pub use manual::ManualGearbox;
pub use torque_converter::TorqueConverterGearbox;

#[derive(Debug, Clone)]
pub enum Gearbox {
    Manual(ManualGearbox),
    TorqueConverter(TorqueConverterGearbox),
    ElectricDrive(ElectricDriveUnit),
}

impl From<ManualGearbox> for Gearbox {
    fn from(g: ManualGearbox) -> Self { Gearbox::Manual(g) }
}

impl From<TorqueConverterGearbox> for Gearbox {
    fn from(g: TorqueConverterGearbox) -> Self { Gearbox::TorqueConverter(g) }
}

impl From<ElectricDriveUnit> for Gearbox {
    fn from(g: ElectricDriveUnit) -> Self { Gearbox::ElectricDrive(g) }
}
