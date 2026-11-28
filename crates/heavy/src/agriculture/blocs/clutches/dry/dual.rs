use crate::agriculture::blocs::clutches::DualClutch;

fn tier_for(disp_l: f64) -> usize {
    if disp_l < 2.5 { 0 }
    else if disp_l < 3.5 { 1 }
    else if disp_l < 4.5 { 2 }
    else if disp_l < 6.0 { 3 }
    else if disp_l < 8.0 { 4 }
    else { 5 }
}

fn build(disp_l: f64) -> DualClutch {
    let torques: [f64; 6] = [350.0, 500.0, 700.0, 950.0, 1300.0, 1800.0];
    let tier = tier_for(disp_l);
    let max_torque_nm = (torques[tier] * 1.4 * 100.0).round() / 100.0;
    DualClutch::dry(max_torque_nm)
}

pub fn i4_2_5() -> DualClutch { build(2.5) }
pub fn i4_3_0() -> DualClutch { build(3.0) }
pub fn i4_3_5() -> DualClutch { build(3.5) }

pub fn i6_4_5() -> DualClutch { build(4.5) }
pub fn i6_5_9() -> DualClutch { build(5.9) }
pub fn i6_6_7() -> DualClutch { build(6.7) }

pub fn v8_6_0() -> DualClutch { build(6.0) }
pub fn v8_8_0() -> DualClutch { build(8.0) }
