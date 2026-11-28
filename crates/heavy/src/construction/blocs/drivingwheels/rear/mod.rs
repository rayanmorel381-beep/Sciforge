pub mod planetary;
pub mod spiral;

pub use planetary::PlanetaryRearAxle;
pub use spiral::SpiralRearAxle;

#[derive(Debug, Clone)]
pub enum RearAxle {
    Spiral(SpiralRearAxle),
    Planetary(PlanetaryRearAxle),
}
