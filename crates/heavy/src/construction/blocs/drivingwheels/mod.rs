pub mod alls;
pub mod front;
pub mod rear;

pub use alls::{CrawlerDrivetrain, FourWheelDrive, TrackType};
pub use front::{ArticulatedFrontAxle, ConventionalFrontAxle, FrontAxle};
pub use rear::{PlanetaryRearAxle, RearAxle, SpiralRearAxle};

#[derive(Debug, Clone)]
pub enum DriveLayout {
    Rwd(RearAxle),
    Fwd4(FourWheelDrive),
    Crawler(CrawlerDrivetrain),
}
