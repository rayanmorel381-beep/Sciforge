pub mod alls;
pub mod front;
pub mod rear;

pub use alls::PortElectricDrive;
pub use front::PortFrontSteering;
pub use rear::{RearAxle, SingleRearAxle, TandemRearAxle};

#[derive(Debug, Clone)]
pub enum DriveLayout {
    Rwd(RearAxle),
    ElectricRwd(PortElectricDrive),
}
