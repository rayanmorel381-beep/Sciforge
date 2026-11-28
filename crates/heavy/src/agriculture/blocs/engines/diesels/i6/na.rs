use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::Inline;
const N: u8 = 6;

fn make(cc_val: u32, bore: f64, stroke: f64, variant: &'static str, cr: f64) -> Bloc {
    Bloc {
        layout: L, cylinders: N,
        displacement_cc: cc_val, bore_mm: bore, stroke_mm: stroke,
        aspiration: Aspiration::Na, variant,
        compression_ratio: cr, max_boost_bar: 0.0,
        conrod_ratio_lambda: 0.3,
        design_safety_factor: 2.5,
        head_variants: vec![Culasse::ohv_2v_1p_bowl(N), Culasse::sohc_2v_1p_pre_chamber(N), Culasse::dohc_4v_1p_bowl(N)],
    }
}

pub fn i6_2_2_std_d(bore: f64, stroke: f64) -> Bloc { make(2197, bore, stroke, "STD_d", 19.5) }
pub fn i6_2_4_std_d(bore: f64, stroke: f64) -> Bloc { make(2392, bore, stroke, "STD_d", 19.5) }
pub fn i6_2_8_std_d(bore: f64, stroke: f64) -> Bloc { make(2798, bore, stroke, "STD_d", 19.5) }

pub fn all() -> Vec<Bloc> {
    vec![
        i6_2_2_std_d(85.0, 76.2),
        i6_2_4_std_d(87.0, 79.5),
        i6_2_8_std_d(90.0, 85.3),
    ]
}
