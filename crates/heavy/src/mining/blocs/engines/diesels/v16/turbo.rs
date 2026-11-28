use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::V;
const N: u8 = 16;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64, boost: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Turbo(1), variant,
        compression_ratio: cr, max_boost_bar: boost,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::ohv_2v_1p_bowl(N), Culasse::sohc_2v_1p_pre_chamber(N)],
    }
}

pub fn v16_10_0_ss_d() -> Bloc { make(10000, 111.0, 103.0, "SS_d", 15.5, 2.2) }
pub fn v16_10_0_ts_d() -> Bloc { make(10000, 111.0, 103.0, "TS_d", 14.5, 2.8) }
pub fn v16_11_0_ss_d() -> Bloc { make(11000, 113.5, 107.5, "SS_d", 15.5, 2.2) }
pub fn v16_11_0_ts_d() -> Bloc { make(11000, 113.5, 107.5, "TS_d", 14.5, 2.8) }

pub fn all() -> Vec<Bloc> {
    vec![
        v16_10_0_ss_d(),
        v16_10_0_ts_d(),
        v16_11_0_ss_d(),
        v16_11_0_ts_d(),
    ]
}
