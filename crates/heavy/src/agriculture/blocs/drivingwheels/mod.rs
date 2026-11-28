pub mod alls;
pub mod front;
pub mod rear;

pub use alls::{ArticulatedFwd, FullTime, OnDemand, PartTime};
pub use front::{Longitudinal, Mfwd, MfwdEngagement, Transverse};
pub use rear::{DeDion, Independent, LiveAxle, TractorDiffType, TractorRearAxle};

#[derive(Debug, Clone)]
pub enum DriveLayout {
    Rwd(TractorRearAxle),
    Mfwd(Mfwd),
    Articulated(ArticulatedFwd),
}