use crate::agriculture::blocs::clutches::WetClutch;

fn tier_for(disp_l: f64) -> usize {
    if disp_l < 3.5 { 0 }
    else if disp_l < 5.0 { 1 }
    else if disp_l < 7.0 { 2 }
    else if disp_l < 10.0 { 3 }
    else { 4 }
}

fn build(disp_l: f64) -> WetClutch {
    let torques: [f64; 5] = [700.0, 950.0, 1300.0, 1800.0, 2500.0];
    let diams: [f64; 5] = [200.0, 220.0, 240.0, 260.0, 280.0];
    let counts: [u8; 5] = [3, 4, 5, 6, 8];
    let tier = tier_for(disp_l);
    let max_torque_nm = (torques[tier] * 1.4 * 100.0).round() / 100.0;
    WetClutch::multi_disc(counts[tier], diams[tier], max_torque_nm)
}

pub fn i4_3_0() -> WetClutch { build(3.0) }
pub fn i4_3_5() -> WetClutch { build(3.5) }

pub fn i6_4_5() -> WetClutch { build(4.5) }
pub fn i6_5_9() -> WetClutch { build(5.9) }
pub fn i6_6_7() -> WetClutch { build(6.7) }
pub fn i6_7_6() -> WetClutch { build(7.6) }

pub fn v8_6_0() -> WetClutch { build(6.0) }
pub fn v8_8_0() -> WetClutch { build(8.0) }
