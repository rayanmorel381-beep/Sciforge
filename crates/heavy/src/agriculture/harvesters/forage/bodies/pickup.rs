#[derive(Debug, Clone)]
pub struct HeaderKit {
    pub working_width_mm: u16,
    pub cutterbar_speed_rpm: u16,
    pub pickup_roller_diameter_mm: u16,
    pub floating_header: bool,
}

pub fn standard() -> HeaderKit {
    HeaderKit {
        working_width_mm: 3000,
        cutterbar_speed_rpm: 1200,
        pickup_roller_diameter_mm: 380,
        floating_header: true,
    }
}

pub fn wide() -> HeaderKit {
    HeaderKit {
        working_width_mm: 4500,
        cutterbar_speed_rpm: 1200,
        pickup_roller_diameter_mm: 380,
        floating_header: true,
    }
}
