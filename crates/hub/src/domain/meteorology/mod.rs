//! Meteorology domain re-exports.
//!
//! Flat namespace over the top-level `meteorology` crate modules:
//! atmosphere, clouds, dynamics, ocean coupling, precipitation,
//! radiation, storms, and winds.

pub use sciforge_lib::meteorology::analysis;
pub use sciforge_lib::meteorology::atmosphere;
pub use sciforge_lib::meteorology::clouds;
pub use sciforge_lib::meteorology::dynamics;
pub use sciforge_lib::meteorology::observations;
pub use sciforge_lib::meteorology::ocean;
pub use sciforge_lib::meteorology::precipitation;
pub use sciforge_lib::meteorology::radar;
pub use sciforge_lib::meteorology::radar_bzip;
pub use sciforge_lib::meteorology::radiation;
pub use sciforge_lib::meteorology::sounding;
pub use sciforge_lib::meteorology::storms;
pub use sciforge_lib::meteorology::winds;
