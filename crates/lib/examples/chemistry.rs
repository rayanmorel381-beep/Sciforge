use sciforge_lib::chemistry::kinetics::reactor::{Mechanism, Reaction, Species, State};

fn main() -> Result<(), &'static str> {
    let species = ["A", "B", "C"]
        .into_iter()
        .zip([4000., 2000., 0.])
        .map(|(name, reference_energy)| Species {
            name: name.into(),
            molar_cv: 20.,
            reference_energy,
        })
        .collect();
    let mechanism = Mechanism {
        reference_temperature_k: 300.,
        species,
        reactions: vec![
            Reaction {
                reactants: vec![1, 0, 0],
                products: vec![0, 1, 0],
                pre_exponential: 1.,
                activation_j_mol: 0.,
            },
            Reaction {
                reactants: vec![0, 1, 0],
                products: vec![0, 0, 1],
                pre_exponential: 2.,
                activation_j_mol: 0.,
            },
        ],
    };
    let initial = State {
        concentrations: vec![1., 0., 0.],
        temperature_k: 300.,
    };
    let times = [0., 0.5, 1.];
    let states = mechanism.simulate(initial, &times, 0.0002)?;
    for (seconds, state) in times.into_iter().zip(&states) {
        println!(
            "{seconds:.1} s: {:?} mol/m³, {:.5} K",
            state.concentrations, state.temperature_k
        );
    }
    let end = states.last().ok_or("missing final state")?;
    assert!((end.temperature_k - 403.1696960723127).abs() < 0.01);
    assert!((end.concentrations.iter().sum::<f64>() - 1.).abs() < 1e-10);
    Ok(())
}
