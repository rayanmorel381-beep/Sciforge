use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::Inline;
const N: u8 = 4;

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

pub fn i4_2_2_sc_d() -> Bloc { make(2197, 93.5, 79.5, "SC_d", 17.5, 1.3) }
pub fn i4_2_4_sc_d() -> Bloc { make(2392, 96.0, 82.0, "SC_d", 17.5, 1.3) }

pub fn all() -> Vec<Bloc> {
    vec![
        i4_2_2_sc_d(),
        i4_2_4_sc_d(),
    ]
}
