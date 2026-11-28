use super::PowerShiftGearbox;

pub fn ps16_rowcrop() -> PowerShiftGearbox {
    PowerShiftGearbox::new(16, vec![6.80, 5.20, 3.98, 3.04, 2.34, 1.79, 1.37, 1.05, 0.80, 0.61, 0.47, 0.36, 0.27, 0.21, 0.16, 0.12], 6.18, 1000.0, 4)
}
pub fn ps16_heavy() -> PowerShiftGearbox {
    PowerShiftGearbox::new(16, vec![7.20, 5.52, 4.22, 3.23, 2.48, 1.90, 1.45, 1.11, 0.85, 0.65, 0.50, 0.38, 0.29, 0.22, 0.17, 0.13], 6.55, 1400.0, 6)
}
