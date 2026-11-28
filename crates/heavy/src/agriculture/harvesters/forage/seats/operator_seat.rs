pub enum SeatSuspensionType {
    Pneumatic,
    Mechanical,
}

pub struct ForageOperatorSeat {
    pub suspension: SeatSuspensionType,
    pub armrests: bool,
    pub heated: bool,
    pub swivel_deg: u8,
}

impl ForageOperatorSeat {
    pub fn mechanical() -> Self {
        Self { suspension: SeatSuspensionType::Mechanical, armrests: true, heated: false, swivel_deg: 0 }
    }

    pub fn pneumatic() -> Self {
        Self { suspension: SeatSuspensionType::Pneumatic, armrests: true, heated: true, swivel_deg: 30 }
    }
}
