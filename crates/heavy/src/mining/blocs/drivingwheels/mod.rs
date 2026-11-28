pub mod alls;
pub mod front;
pub mod rear;

pub use alls::ElectricRearDrive;
pub use front::{ArticulatedMiningAxle, ConventionalMiningAxle, FrontAxle};
pub use rear::{PlanetaryMiningAxle, RearAxle, SpiralMiningAxle};

#[derive(Debug, Clone)]
pub enum DriveLayout {
    Rwd(RearAxle),
    ElectricRwd(ElectricRearDrive),
}
