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

pub fn i4_1_8_sc_d() -> Bloc { make(1798, 85.5, 77.9, "SC_d", 18.0, 0.9) }
pub fn i4_2_0_sc_d() -> Bloc { make(1998, 88.0, 81.5, "SC_d", 18.0, 0.9) }

pub fn all() -> Vec<Bloc> {
    vec![
        i4_1_8_sc_d(),
        i4_2_0_sc_d(),
    ]
}
