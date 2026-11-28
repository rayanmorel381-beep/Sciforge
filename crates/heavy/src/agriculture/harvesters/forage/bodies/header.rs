pub struct ForageHeader {
    pub working_width_mm: u16,
    pub cutterbar_speed_rpm: u16,
    pub pickup_roller_diameter_mm: u16,
    pub floating_header: bool,
}

impl ForageHeader {
    pub fn pickup(working_width_mm: u16) -> Self {
        Self {
            working_width_mm,
            cutterbar_speed_rpm: 1200,
            pickup_roller_diameter_mm: 380,
            floating_header: true,
        }
    }

    pub fn direct_cut(working_width_mm: u16) -> Self {
        Self {
            working_width_mm,
            cutterbar_speed_rpm: 1800,
            pickup_roller_diameter_mm: 0,
            floating_header: false,
        }
    }
}
