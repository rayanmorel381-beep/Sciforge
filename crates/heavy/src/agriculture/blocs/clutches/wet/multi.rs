use crate::agriculture::blocs::clutches::WetClutch;

fn tier_for(disp_l: f64) -> usize {
    if disp_l < 4.5 { 0 }
    else if disp_l < 6.5 { 1 }
    else if disp_l < 9.0 { 2 }
    else { 3 }
}

fn build(disp_l: f64) -> WetClutch {
    let torques: [f64; 4] = [1300.0, 1800.0, 2500.0, 3400.0];
    let diams: [f64; 4] = [180.0, 200.0, 220.0, 240.0];
    let counts: [u8; 4] = [8, 10, 12, 14];
    let tier = tier_for(disp_l);
    let max_torque_nm = (torques[tier] * 1.5 * 100.0).round() / 100.0;
    WetClutch::multi_disc(counts[tier], diams[tier], max_torque_nm)
}

pub fn i6_4_5() -> WetClutch { build(4.5) }
pub fn i6_5_9() -> WetClutch { build(5.9) }
pub fn i6_6_7() -> WetClutch { build(6.7) }

pub fn v8_6_0() -> WetClutch { build(6.0) }
pub fn v8_8_0() -> WetClutch { build(8.0) }

pub fn v12_10_0() -> WetClutch { build(10.0) }
pub fn v12_12_0() -> WetClutch { build(12.0) }
