pub mod planetary;
pub mod spiral;

pub use planetary::PlanetaryMiningAxle;
pub use spiral::SpiralMiningAxle;

#[derive(Debug, Clone)]
pub enum RearAxle {
    Planetary(PlanetaryMiningAxle),
    Spiral(SpiralMiningAxle),
}
