use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::V;
const N: u8 = 16;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Na, variant,
        compression_ratio: cr, max_boost_bar: 0.0,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::ohv_2v_1p_bowl(N), Culasse::sohc_2v_1p_pre_chamber(N)],
    }
}

pub fn v16_10_0_std_d(bore: f64, stroke: f64) -> Bloc { make(10000, bore, stroke, "STD_d", 16.5) }
pub fn v16_11_0_std_d(bore: f64, stroke: f64) -> Bloc { make(11000, bore, stroke, "STD_d", 16.5) }

pub fn all() -> Vec<Bloc> {
    vec![
        v16_10_0_std_d(111.0, 103.0),
        v16_11_0_std_d(113.5, 107.5),
    ]
}
