pub mod dry;
pub mod dual;
pub mod wet;

pub use dry::DryCutch;
pub use dual::{DualClutch, DualClutchKind};
pub use wet::WetClutch;

#[derive(Debug, Clone)]
pub enum Clutch {
    Dry(DryCutch),
    Wet(WetClutch),
    Dual(DualClutch),
}

impl From<DryCutch> for Clutch {
    fn from(c: DryCutch) -> Self { Clutch::Dry(c) }
}

impl From<WetClutch> for Clutch {
    fn from(c: WetClutch) -> Self { Clutch::Wet(c) }
}

impl From<DualClutch> for Clutch {
    fn from(c: DualClutch) -> Self { Clutch::Dual(c) }
}
