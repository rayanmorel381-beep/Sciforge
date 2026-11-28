pub struct ForageSafety {
    pub pto_guard: bool,
    pub stone_protection: bool,
    pub header_shield: bool,
    pub operator_presence_detection: bool,
    pub emergency_stop: bool,
}

impl ForageSafety {
    pub fn standard() -> Self {
        Self {
            pto_guard: true,
            stone_protection: true,
            header_shield: true,
            operator_presence_detection: false,
            emergency_stop: true,
        }
    }

    pub fn full() -> Self {
        Self {
            pto_guard: true,
            stone_protection: true,
            header_shield: true,
            operator_presence_detection: true,
            emergency_stop: true,
        }
    }
}
