//! Cross-domain scientific bridges.
//!
//! Modules that sit at the intersection of two or more disciplines:
//! astrophysics, biochemistry, geophysics, astrobiology, and others.

#[cfg(feature = "astrobiology")]
pub mod astrobiology;
#[cfg(feature = "astrochemistry")]
pub mod astrochemistry;
#[cfg(feature = "astrophysics")]
pub mod astrophysics;
#[cfg(feature = "atmospheric_chemistry")]
pub mod atmospheric_chemistry;
#[cfg(feature = "atmospheric_physics")]
pub mod atmospheric_physics;
#[cfg(feature = "biochemistry")]
pub mod biochemistry;
#[cfg(feature = "biomathematics")]
pub mod biomathematics;
#[cfg(feature = "biophysics")]
pub mod biophysics;
#[cfg(feature = "geochemistry")]
pub mod geochemistry;
#[cfg(feature = "geophysics")]
pub mod geophysics;
#[cfg(feature = "mathematical_physics")]
pub mod mathematical_physics;
#[cfg(feature = "planetary_geology")]
pub mod planetary_geology;
