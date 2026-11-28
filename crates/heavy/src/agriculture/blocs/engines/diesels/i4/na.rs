use crate::components::powertrain::engines::thermals::assemblies::{aspiration::Aspiration, bloc::Bloc, layout::Layout};
use crate::components::powertrain::engines::thermals::parts::culasses::Culasse;

const L: Layout = Layout::Inline;
const N: u8 = 4;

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

pub fn i4_1_6_std_d(bore: f64, stroke: f64) -> Bloc { make(1598, bore, stroke, "STD_d", 19.5) }
pub fn i4_1_8_std_d(bore: f64, stroke: f64) -> Bloc { make(1798, bore, stroke, "STD_d", 19.5) }
pub fn i4_2_0_std_d(bore: f64, stroke: f64) -> Bloc { make(1998, bore, stroke, "STD_d", 19.5) }

pub fn all() -> Vec<Bloc> {
    vec![
        i4_1_6_std_d(82.0, 75.6),
        i4_1_8_std_d(85.5, 77.9),
        i4_2_0_std_d(88.0, 81.5),
    ]
}
