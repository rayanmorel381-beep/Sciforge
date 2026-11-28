pub enum EmissionStandard {
    StageV,
    Tier4Final,
    StageIIIB,
}

pub struct ForageExhaust {
    pub standard: EmissionStandard,
    pub dpf: bool,
    pub scr: bool,
    pub def_tank_liters: u16,
    pub muffler_diameter_mm: u16,
}

impl ForageExhaust {
    pub fn stage_v(def_tank_liters: u16) -> Self {
        Self {
            standard: EmissionStandard::StageV,
            dpf: true,
            scr: true,
            def_tank_liters,
            muffler_diameter_mm: 180,
        }
    }

    pub fn tier4_final(def_tank_liters: u16) -> Self {
        Self {
            standard: EmissionStandard::Tier4Final,
            dpf: true,
            scr: true,
            def_tank_liters,
            muffler_diameter_mm: 180,
        }
    }
}
