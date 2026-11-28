use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::V;
const N: u8 = 8;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64, boost: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Supercharged, variant,
        compression_ratio: cr, max_boost_bar: boost,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::dohc_4v_1p_bowl(N), Culasse::dohc_4v_2p_bowl(N)],
    }
}

pub fn v8_5_2_sc_d() -> Bloc { make(5200, 103.0, 97.0, "SC_d", 16.5, 1.4) }
pub fn v8_6_0_sc_d() -> Bloc { make(6000, 106.0, 102.0, "SC_d", 16.5, 1.4) }

pub fn all() -> Vec<Bloc> {
    vec![
        v8_5_2_sc_d(),
        v8_6_0_sc_d(),
    ]
}
