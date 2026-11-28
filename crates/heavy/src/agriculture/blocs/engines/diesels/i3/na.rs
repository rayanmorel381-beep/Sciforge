use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::Inline;
const N: u8 = 3;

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

pub fn i3_0_8_std_d(bore: f64, stroke: f64) -> Bloc { make(816, bore, stroke, "STD_d", 20.5) }
pub fn i3_0_9_std_d(bore: f64, stroke: f64) -> Bloc { make(918, bore, stroke, "STD_d", 20.5) }
pub fn i3_1_0_std_d(bore: f64, stroke: f64) -> Bloc { make(1020, bore, stroke, "STD_d", 20.5) }

pub fn all() -> Vec<Bloc> {
    vec![
        i3_0_8_std_d(74.4, 46.9),
        i3_0_9_std_d(76.6, 50.2),
        i3_1_0_std_d(78.9, 54.1),
    ]
}
