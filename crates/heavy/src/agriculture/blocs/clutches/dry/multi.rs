use crate::agriculture::blocs::clutches::DryCutch;

fn tier_for(disp_l: f64) -> usize {
    if disp_l < 2.5 { 0 }
    else if disp_l < 3.5 { 1 }
    else if disp_l < 4.5 { 2 }
    else if disp_l < 6.0 { 3 }
    else if disp_l < 8.0 { 4 }
    else if disp_l < 11.0 { 5 }
    else if disp_l < 16.0 { 6 }
    else { 7 }
}

fn build(disp_l: f64) -> DryCutch {
    let torques: [f64; 8] = [350.0, 500.0, 700.0, 950.0, 1300.0, 1800.0, 2500.0, 3400.0];
    let diams: [f64; 8] = [260.0, 285.0, 305.0, 330.0, 355.0, 380.0, 410.0, 450.0];
    let tier = tier_for(disp_l);
    let max_torque_nm = (torques[tier] * 1.6 * 100.0).round() / 100.0;
    DryCutch::twin(diams[tier], max_torque_nm)
}

pub fn i4_2_5() -> DryCutch { build(2.5) }
pub fn i4_3_0() -> DryCutch { build(3.0) }
pub fn i4_3_5() -> DryCutch { build(3.5) }
pub fn i4_4_0() -> DryCutch { build(4.0) }

pub fn i6_4_5() -> DryCutch { build(4.5) }
pub fn i6_5_9() -> DryCutch { build(5.9) }
pub fn i6_6_7() -> DryCutch { build(6.7) }
pub fn i6_7_6() -> DryCutch { build(7.6) }

pub fn v8_6_0() -> DryCutch { build(6.0) }
pub fn v8_8_0() -> DryCutch { build(8.0) }
