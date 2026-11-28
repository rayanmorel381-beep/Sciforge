use sciforge_lib::biology::enzyme::kinetics::{michaelis_menten, michaelis_menten_competitive};

fn main() {
    let vmax = 12.; // µmol/(L min)
    let km = 2.; // mmol/L
    let inhibitor = 1.; // mmol/L
    let ki = 1.; // mmol/L
    for (substrate, control_ref, inhibited_ref) in [(0., 0., 0.), (2., 6., 4.), (4., 8., 6.)] {
        let control = michaelis_menten(substrate, vmax, km);
        let inhibited = michaelis_menten_competitive(substrate, vmax, km, inhibitor, ki);
        println!("{substrate} mmol/L: control {control:.3}, inhibited {inhibited:.3} µmol/(L min)");
        assert!((control - control_ref).abs() < 1e-12 && (inhibited - inhibited_ref).abs() < 1e-12);
    }
}
