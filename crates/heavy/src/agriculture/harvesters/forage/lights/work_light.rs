pub enum ForageLightType {
    Halogen,
    Led,
    Xenon,
}

pub struct ForageWorkLight {
    pub light_type: ForageLightType,
    pub count: u8,
    pub lumen_per_unit: u16,
    pub beam_angle_deg: u8,
}

impl ForageWorkLight {
    pub fn halogen(count: u8) -> Self {
        Self { light_type: ForageLightType::Halogen, count, lumen_per_unit: 1500, beam_angle_deg: 60 }
    }

    pub fn led(count: u8) -> Self {
        Self { light_type: ForageLightType::Led, count, lumen_per_unit: 4500, beam_angle_deg: 80 }
    }
}
