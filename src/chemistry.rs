use crate::{Result, generate::*};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    let cp = crate::lineage::scalar(
        reports,
        DomainType::Chemistry,
        "molar_isobaric_heat_capacity",
        &[("degrees_of_freedom", 3.)],
    )?;
    let ts = (275..=375).step_by(5);
    // Preserve the regular grid and include the NIST-JANAF standard-state temperature.
    let mut helium_temperatures: Vec<f64> = ts.clone().map(f64::from).collect();
    helium_temperatures.push(298.15);
    helium_temperatures.sort_by(f64::total_cmp);
    b.emit("heat_capacity_curve","Classical dilute monatomic gas, molar heat capacity at constant pressure",helium_temperatures.iter().copied().map(|t|json!({"species":"He","phase":"ideal gas","temperature":q(t,"K"),"heat_capacity":q(&cp,"J/mol/K"),"basis":"molar"})).collect())?;
    b.emit("thermochemical_property","Sensible molar enthalpy relative to 298.15 K for monatomic ideal helium",helium_temperatures.iter().copied().map(|t|Ok(json!({"species":"He","phase":"ideal gas","property":"relative molar enthalpy","value":q(crate::lineage::scalar(reports,DomainType::Physics,"enthalpy_ideal",&[("n_moles",1.),("cp",cp["value"].as_f64().ok_or("missing heat capacity")?),("temperature",t-298.15)])?,"J/mol"),"temperature":q(t,"K"),"standard_state":"ideal gas at 1 bar; H(298.15 K)=0"}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("equilibrium_constant","Isomerization with constant standard Gibbs energy -5 kJ/mol",ts.map(|t|Ok(json!({"reaction":"model A <=> B","temperature":q(t as f64,"K"),"value":crate::lineage::scalar(reports, DomainType::Chemistry, "equilibrium_constant_from_gibbs", &[("delta_g", -5000.), ("t", t as f64)])?,"activity_convention":"dimensionless ideal activities","representation":"linear"}))).collect::<Result<Vec<_>>>()?)?;
    let mut solutions = (1..=100).map(|i|Ok(json!({"solution":format!("NaCl-{i}mM"),"solvent":"water","solute":"NaCl","concentration":q(crate::lineage::scalar(reports,DomainType::Chemistry,"molarity",&[("moles_solute",i as f64),("volume_liters",1000.)])?,"mol/L"),"concentration_basis":"amount per final solution volume"}))).collect::<Result<Vec<_>>>()?;
    let molarity=crate::lineage::scalar(reports,DomainType::Chemistry,"molarity",&[("moles_solute",0.133),("volume_liters",0.355)])?;
    solutions.push(json!({"solution":"OpenStax sucrose beverage","solute":"sucrose","solvent":"water","concentration_basis":"0.133 mol per 355 mL of final beverage","concentration":q(molarity,"mol/L")}));
    b.emit("solution_composition","NaCl concentration sweep and OpenStax sucrose preparation",solutions)?;
    b.emit("electrode_potential","Ideal hydrogen electrode at unit hydrogen fugacity and 298.15 K",(0..=14).map(|ph|Ok(json!({"half_reaction":"2 H+ + 2 e- <=> H2","potential":q(crate::lineage::scalar(reports, DomainType::Chemistry, "nernst_potential", &[("e0", 0.), ("n", 2.), ("q", 10f64.powi(2*ph)), ("t", 298.15)])?,"V"),"reference_electrode":"SHE","temperature":q(298.15,"K"),"conditions":format!("pH {ph}; hydrogen fugacity 1 bar") }))).collect::<Result<Vec<_>>>()?)?;
    let mut phases = Vec::new();
    for i in 0..=20 {
        let x = f64::from(i) / 20.;
        let experiment = Experiment::new(DomainType::Chemistry, "binary_raoult_equilibrium")
            .param("x_a", ParameterValue::Scalar(x))
            .param("p_a", ParameterValue::Scalar(10000.))
            .param("p_b", ParameterValue::Scalar(20000.));
        let result = crate::lineage::Recorded::run(reports, &experiment)?;
        let p = result.field("/0")?;
        for (phase, a, b) in [("liquid", json!(x), polynomial_field(reports, &[1., -1.], x)?), ("vapor", result.field("/1")?, result.field("/2")?)] {
            phases.push(json!({"mixture":"model A/B","pressure":q(&p,"Pa"),"temperature":q(300.,"K"),"phase":phase,"component_fractions":{"A":a,"B":b},"basis":"mole"}));
        }
    }
    b.emit(
        "phase_equilibrium",
        "Ideal binary liquid, model pure-component vapor pressures 10 and 20 kPa at 300 K",
        phases,
    )?;
    let mut transmission = Vec::new();
    for &(nm, at_10_mm, _) in crate::public_controls::BK7_TRANSMISSION {
        let absorbance = crate::lineage::scalar(reports, DomainType::Chemistry,
            "transmittance_to_absorbance", &[("transmittance", at_10_mm)])?;
        let per_cm = absorbance["value"].as_f64().ok_or("missing 1 cm absorbance")?;
        let scaled = polynomial_field(reports, &[0., per_cm], 2.5)?;
        let at_25_mm = crate::lineage::scalar(reports, DomainType::Chemistry,
            "absorbance_to_transmittance", &[("absorbance", scaled["value"].as_f64().ok_or("missing 2.5 cm absorbance")?)])?;
        transmission.push(json!({"wavelength_nm":nm, "internal_transmittance_10_mm":at_10_mm,
            "absorbance_10_mm":absorbance,"absorbance_25_mm":scaled,"internal_transmittance_25_mm":at_25_mm}));
    }
    b.asset("spectrum","bk7-transmission.json",json!(transmission))?;
    b.emit("spectrum","Gaussian absorption band centred at 500 nm; sigma 10 nm",(450..=550).map(|w|Ok(json!({"technique":"model absorption spectrophotometry","coordinate":q(w as f64,"nm"),"signal":q(crate::lineage::scalar(reports,DomainType::Maths,"gaussian_field",&[("sigma",10.),("x",w as f64-500.),("y",0.),("baseline",0.),("amplitude",1.)])?,"1"),"reference":"unit continuum transmission before absorption","resolution":q(1.,"nm"),"preparation":"ideal isolated absorber"}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("crystal_structure","Ideal CsCl prototype with specified 0.4 nm cubic lattice", [("Cs",[0.;3]),("Cl",[0.5;3])].into_iter().map(|(s,pos)|json!({"crystal":"model CsCl prototype","cell_lengths":vec3([0.4;3],"nm"),"cell_angles":vec3([90.;3],"deg"),"species":s,"site_position":vec3(pos,"1"),"coordinate_type":"fractional","occupancy":1.})).collect())?;
    let mut acids:Vec<_>=(1..=12).map(|i|json!({"reaction":format!("HA_{i} <=> H+ + A_{i}-"),"dissociation_step":1,"pka":i as f64,"solvent":"water, ideal model","temperature":q(298.15,"K")})).collect();
    for (reaction,ka) in [("acetic acid",1.75e-5),("formic acid",1.77e-4)] {
        let pka=crate::lineage::scalar(reports,DomainType::Chemistry,"pka_from_ka",&[("ka",ka)])?;
        acids.push(json!({"reaction":reaction,"dissociation_step":1,"pka":pka,"solvent":"water","temperature":q(298.15,"K")}));
    }
    b.emit("acid_base_dissociation","Prescribed pKa sweep and tabulated aqueous acids at 25 Celsius",acids)?;

    let peroxide_rate=0.1155;
    let mut peroxide=Vec::new();
    for hours in [0.,6.,12.,18.,24.] {
        let value=crate::lineage::scalar(reports,DomainType::Chemistry,"concentration_first_order",&[("c0",1.),("k",peroxide_rate),("t",hours)])?;
        peroxide.push(json!({"hours":hours,"molarity":value}));
    }
    b.asset("kinetic_rate_law","openstax-peroxide.json",json!(peroxide))?;
    b.emit("kinetic_rate_law","First-order model and OpenStax aqueous hydrogen peroxide decomposition",vec![
        json!({"reaction":"A -> B","expression":"rate = k [A]","reaction_orders":{"A":1.},"rate_constant":q(0.01,"1/s")}),
        json!({"reaction":"2 H2O2 -> 2 H2O + O2","expression":"-d[H2O2]/dt = k [H2O2]","reaction_orders":{"H2O2":1.},"rate_constant":q(peroxide_rate,"1/h")})
    ])?;
    b.emit("concentration_time_series","First-order batch reactor with initial concentration 1 mol/L", (0..=600).map(|i|{let t=f64::from(i);Ok(json!({"mixture":"closed isothermal model","species":"model A","time":q(t,"s"),"concentration":q(crate::lineage::scalar(reports, DomainType::Chemistry, "concentration_first_order", &[("c0", 1.), ("k", 0.01), ("t", t)])?,"mol/L"),"temperature":q(298.15,"K"),"replicate":1,"quantification_limit":q(0.,"mol/L")}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("analytical_calibration","Ideal Beer-Lambert calibration, 1 cm path, molar absorptivity 1000 L/mol/cm",(0..=100).map(|i|{let c=f64::from(i)/100000.;Ok(json!({"analyte":"ideal absorber","standard":"simulated aqueous standard","concentration":q(c,"mol/L"),"signal":q(crate::lineage::scalar(reports, DomainType::Chemistry, "beer_lambert", &[("epsilon", 1000.), ("path_length", 1.), ("concentration", c)])?,"1"),"blank":q(0.,"1"),"replicate":1,"calibration_range":"0 to 0.001 mol/L","fit_model":"linear through origin"}))}).collect::<Result<Vec<_>>>()?)?;
    b.write(
        "species",
        "compiled",
        "Water dissociation species",
        ["H2O", "H3O+", "OH-"]
            .into_iter()
            .zip([0, 1, -1])
            .map(|(s, c)| json!({"species_id":s,"formula":s,"charge":c}))
            .collect(),
    )?;
    b.write("reaction_stoichiometry","compiled","Conservation of atoms and charge in water autoionization",[("H2O",-2.),("H3O+",1.),("OH-",1.)].into_iter().map(|(s,c)|json!({"reaction":"2 H2O <=> H3O+ + OH-","species":s,"phase":"aqueous","signed_coefficient":c})).collect())
}
