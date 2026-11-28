pub mod engines;
pub mod gearboxes;
pub mod clutches;
pub mod differentials;
pub mod drivelines;
pub mod drivingwheels;
pub mod powerpacks;
pub mod bellhousings;

pub use bellhousings::Bellhousing;
pub use clutches::Clutch;
pub use differentials::Differential;
pub use drivelines::{
    CvJoint, CvJointKind, Halfshaft, HalfshaftKind, HubKind, LowRange, Propshaft, PropshaftKind,
    TransferCase, TransferCaseKind, WheelBoltPattern, WheelHub,
};
pub use drivingwheels::{DriveLayout, ElectricRearDrive};
pub use drivingwheels::{ArticulatedMiningAxle, ConventionalMiningAxle, FrontAxle, PlanetaryMiningAxle, RearAxle, SpiralMiningAxle};
pub use gearboxes::{ElectricDriveUnit, Gearbox, ManualGearbox, TorqueConverterGearbox};
pub use powerpacks::IcePowerpack;

pub use crate::components::powertrain::{
    engines::thermals::assemblies::{bloc::Bloc, engine::Engine, fuel::Fuel},
};
