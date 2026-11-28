pub mod engines;
pub mod gearboxes;
pub mod bellhousings;
pub mod clutches;
pub mod differentials;
pub mod drivelines;
pub mod drivingwheels;
pub mod powerpacks;

pub use bellhousings::Bellhousing;
pub use clutches::Clutch;
pub use differentials::Differential;
pub use drivelines::{
    CvJoint, CvJointKind, Halfshaft, HalfshaftKind, HubKind, LowRange, Propshaft, PropshaftKind,
    TransferCase, TransferCaseKind, WheelBoltPattern, WheelHub,
};
pub use drivingwheels::{DriveLayout, Fwd, Rwd, Awd};
pub use gearboxes::Gearbox;


pub use sciforge_components::powertrain::{
    engines::{
        electrics::{BatteryPack, CellFormat, EMotor, Inverter},
        thermals::assemblies::{bloc::Bloc, engine::Engine, fuel::Fuel},
    },
};
