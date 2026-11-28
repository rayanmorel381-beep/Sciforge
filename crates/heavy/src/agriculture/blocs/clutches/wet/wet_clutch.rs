#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WetClutchKind {
    Industrial,
    MultiDisc,
}

#[derive(Debug, Clone)]
pub struct WetClutch {
    pub kind: WetClutchKind,
    pub disc_count: u8,
    pub disc_diameter_mm: f64,
    pub max_torque_nm: f64,
}

impl WetClutch {
    pub fn industrial(disc_count: u8, disc_diameter_mm: f64, max_torque_nm: f64) -> Self {
        Self { kind: WetClutchKind::Industrial, disc_count, disc_diameter_mm, max_torque_nm }
    }

    pub fn multi_disc(disc_count: u8, disc_diameter_mm: f64, max_torque_nm: f64) -> Self {
        Self { kind: WetClutchKind::MultiDisc, disc_count, disc_diameter_mm, max_torque_nm }
    }
}
