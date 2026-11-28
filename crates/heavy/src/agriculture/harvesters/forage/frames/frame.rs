pub enum FrameType {
    RigidArticulated,
    Monocoque,
}

pub struct ForageFrame {
    pub frame_type: FrameType,
    pub wheelbase_mm: u16,
    pub gross_vehicle_mass_kg: u16,
    pub steel_grade: u16,
}

impl ForageFrame {
    pub fn rigid(wheelbase_mm: u16, gross_vehicle_mass_kg: u16) -> Self {
        Self { frame_type: FrameType::Monocoque, wheelbase_mm, gross_vehicle_mass_kg, steel_grade: 355 }
    }

    pub fn articulated(wheelbase_mm: u16, gross_vehicle_mass_kg: u16) -> Self {
        Self { frame_type: FrameType::RigidArticulated, wheelbase_mm, gross_vehicle_mass_kg, steel_grade: 355 }
    }
}
