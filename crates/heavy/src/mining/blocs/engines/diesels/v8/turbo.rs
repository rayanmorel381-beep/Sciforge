use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::V;
const N: u8 = 8;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64, boost: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Turbo(1), variant,
        compression_ratio: cr, max_boost_bar: boost,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::ohv_2v_1p_bowl(N), Culasse::sohc_2v_1p_pre_chamber(N), Culasse::dohc_4v_1p_bowl(N), Culasse::dohc_4v_2p_bowl(N)],
    }
}

pub fn v8_5_9_ss_d() -> Bloc { make(5900, 104.5, 99.0, "SS_d", 16.5, 1.9) }
pub fn v8_5_9_ts_d() -> Bloc { make(5900, 104.5, 99.0, "TS_d", 15.5, 2.5) }
pub fn v8_6_5_ss_d() -> Bloc { make(6500, 107.0, 103.5, "SS_d", 16.5, 1.9) }
pub fn v8_6_5_ts_d() -> Bloc { make(6500, 107.0, 103.5, "TS_d", 15.5, 2.5) }
pub fn v8_7_2_ss_d() -> Bloc { make(7200, 110.0, 108.0, "SS_d", 16.5, 1.9) }
pub fn v8_7_2_ts_d() -> Bloc { make(7200, 110.0, 108.0, "TS_d", 15.5, 2.5) }

pub fn all() -> Vec<Bloc> {
    vec![
        v8_5_9_ss_d(),
        v8_5_9_ts_d(),
        v8_6_5_ss_d(),
        v8_6_5_ts_d(),
        v8_7_2_ss_d(),
        v8_7_2_ts_d(),
    ]
}
