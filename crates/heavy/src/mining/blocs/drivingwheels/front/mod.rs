pub mod articulated;
pub mod conventional;

pub use articulated::ArticulatedMiningAxle;
pub use conventional::ConventionalMiningAxle;

#[derive(Debug, Clone)]
pub enum FrontAxle {
    Conventional(ConventionalMiningAxle),
    Articulated(ArticulatedMiningAxle),
}
