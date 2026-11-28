use super::PowerShiftGearbox;

pub fn ps18_highpower() -> PowerShiftGearbox {
    PowerShiftGearbox::new(18, vec![8.00, 6.27, 4.91, 3.85, 3.02, 2.36, 1.85, 1.45, 1.14, 0.89, 0.70, 0.55, 0.43, 0.34, 0.26, 0.21, 0.16, 0.13], 7.30, 1600.0, 6)
}
pub fn ps18_xheavy() -> PowerShiftGearbox {
    PowerShiftGearbox::new(18, vec![8.50, 6.67, 5.22, 4.09, 3.21, 2.51, 1.97, 1.54, 1.21, 0.95, 0.74, 0.58, 0.46, 0.36, 0.28, 0.22, 0.17, 0.14], 7.75, 1900.0, 8)
}
