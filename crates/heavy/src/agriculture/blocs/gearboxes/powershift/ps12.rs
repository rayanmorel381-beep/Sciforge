use super::PowerShiftGearbox;

pub fn ps12_compact() -> PowerShiftGearbox {
    PowerShiftGearbox::new(12, vec![5.96, 4.30, 3.10, 2.24, 1.70, 1.23, 0.94, 0.72, 0.55, 0.42, 0.32, 0.25], 5.40, 600.0, 3)
}
pub fn ps12_utility() -> PowerShiftGearbox {
    PowerShiftGearbox::new(12, vec![6.20, 4.48, 3.22, 2.33, 1.76, 1.28, 0.97, 0.74, 0.57, 0.43, 0.33, 0.26], 5.65, 900.0, 4)
}
pub fn ps12_heavy() -> PowerShiftGearbox {
    PowerShiftGearbox::new(12, vec![6.60, 4.78, 3.44, 2.49, 1.89, 1.37, 1.04, 0.80, 0.61, 0.47, 0.36, 0.28], 6.00, 1200.0, 4)
}
