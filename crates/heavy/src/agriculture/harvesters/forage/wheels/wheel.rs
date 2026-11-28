pub enum WheelPosition {
    Drive,
    Gauge,
    Transport,
}

pub struct ForageWheel {
    pub position: WheelPosition,
    pub rim_diameter_in: u8,
    pub tyre_width_mm: u16,
    pub tyre_aspect_ratio: u8,
    pub dual_tyre: bool,
}

impl ForageWheel {
    pub fn drive(rim_diameter_in: u8, tyre_width_mm: u16) -> Self {
        Self { position: WheelPosition::Drive, rim_diameter_in, tyre_width_mm, tyre_aspect_ratio: 85, dual_tyre: false }
    }

    pub fn gauge(rim_diameter_in: u8, tyre_width_mm: u16) -> Self {
        Self { position: WheelPosition::Gauge, rim_diameter_in, tyre_width_mm, tyre_aspect_ratio: 70, dual_tyre: false }
    }

    pub fn dual_drive(rim_diameter_in: u8, tyre_width_mm: u16) -> Self {
        Self { position: WheelPosition::Drive, rim_diameter_in, tyre_width_mm, tyre_aspect_ratio: 85, dual_tyre: true }
    }
}
