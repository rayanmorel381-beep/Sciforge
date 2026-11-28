pub struct ForageFuelSystem {
    pub diesel_tank_liters: u16,
    pub def_tank_liters: u16,
    pub fuel_consumption_l_per_h: f64,
    pub fuel_filter_micron: u8,
}

impl ForageFuelSystem {
    pub fn new(diesel_tank_liters: u16, def_tank_liters: u16, fuel_consumption_l_per_h: f64) -> Self {
        Self {
            diesel_tank_liters,
            def_tank_liters,
            fuel_consumption_l_per_h,
            fuel_filter_micron: 5,
        }
    }

    pub fn small() -> Self { Self::new(400, 35, 28.0) }
    pub fn medium() -> Self { Self::new(600, 55, 38.0) }
    pub fn large() -> Self { Self::new(900, 80, 52.0) }
}
