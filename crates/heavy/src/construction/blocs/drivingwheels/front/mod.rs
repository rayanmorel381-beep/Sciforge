pub mod articulated;
pub mod conventional;

pub use articulated::ArticulatedFrontAxle;
pub use conventional::ConventionalFrontAxle;

#[derive(Debug, Clone)]
pub enum FrontAxle {
    Conventional(ConventionalFrontAxle),
    Articulated(ArticulatedFrontAxle),
}
