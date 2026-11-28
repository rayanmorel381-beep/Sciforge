use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::V;
const N: u8 = 6;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Na, variant,
        compression_ratio: cr, max_boost_bar: 0.0,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::sohc_2v_1p_pre_chamber(N), Culasse::dohc_4v_1p_bowl(N)],
    }
}

pub fn v6_3_0_std_g(bore: f64, stroke: f64) -> Bloc { make(2998, bore, stroke, "STD_g", 10.0) }
pub fn v6_3_5_std_g(bore: f64, stroke: f64) -> Bloc { make(3500, bore, stroke, "STD_g", 10.0) }

pub fn all() -> Vec<Bloc> {
    vec![
        v6_3_0_std_g(95.0, 88.0),
        v6_3_5_std_g(99.0, 94.0),
    ]
}
