pub enum SuspensionLayout {
    FrontAxleOnly,
    AllAxle,
}

pub struct ForageSuspension {
    pub layout: SuspensionLayout,
    pub front_axle_travel_mm: u16,
    pub cab_isolation: bool,
}

impl ForageSuspension {
    pub fn front_only(front_axle_travel_mm: u16) -> Self {
        Self { layout: SuspensionLayout::FrontAxleOnly, front_axle_travel_mm, cab_isolation: false }
    }

    pub fn full(front_axle_travel_mm: u16) -> Self {
        Self { layout: SuspensionLayout::AllAxle, front_axle_travel_mm, cab_isolation: true }
    }
}
