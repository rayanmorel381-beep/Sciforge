use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::Inline;
const N: u8 = 4;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64, boost: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Turbo(1), variant,
        compression_ratio: cr, max_boost_bar: boost,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::ohv_2v_1p_bowl(N), Culasse::sohc_2v_1p_pre_chamber(N), Culasse::dohc_4v_1p_bowl(N)],
    }
}

pub fn i4_2_2_ss_d() -> Bloc { make(2197, 93.5, 79.5, "SS_d", 18.0, 1.8) }
pub fn i4_2_2_ts_d() -> Bloc { make(2197, 93.5, 79.5, "TS_d", 17.0, 2.4) }
pub fn i4_2_4_ss_d() -> Bloc { make(2392, 96.0, 82.0, "SS_d", 18.0, 1.8) }
pub fn i4_2_4_ts_d() -> Bloc { make(2392, 96.0, 82.0, "TS_d", 17.0, 2.4) }

pub fn all() -> Vec<Bloc> {
    vec![
        i4_2_2_ss_d(),
        i4_2_2_ts_d(),
        i4_2_4_ss_d(),
        i4_2_4_ts_d(),
    ]
}
