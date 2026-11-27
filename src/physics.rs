use crate::{Result, generate::*};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    const R: f64 = 8.31446261815324;
    let ts = (250..=350).step_by(5);
    let mut air_temperatures: Vec<f64> = ts.clone().map(f64::from).collect();
    air_temperatures.extend((-25..=35).step_by(5).map(|c| f64::from(c) + 273.15));
    air_temperatures.sort_by(f64::total_cmp);
    b.emit("acoustic_measurement","Lossless ideal diatomic air, gamma=1.4, molar mass 0.02897 kg/mol",air_temperatures.iter().copied().map(|t|Ok(json!({"medium":"ideal dry air","temperature":q(t,"K"),"pressure":q(101325.,"Pa"),"frequency":q(1000.,"Hz"),"sound_speed":q(crate::lineage::scalar(reports, DomainType::Physics, "sound_speed_ideal_gas", &[("gamma", 1.4), ("r", R), ("t", t), ("m", 0.02897)])?,"m/s"),"attenuation":q(0.,"Np/m"),"convention":"amplitude"}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("thermodynamic_path","One mole of ideal gas expanding reversibly and isothermally at 300 K",(0..=40).map(|i|{let v=0.01+0.00025*f64::from(i);let w=crate::lineage::scalar(reports, DomainType::Physics, "isothermal_work_by_gas", &[("n_moles", 1.), ("temperature", 300.), ("v1", 0.01), ("v2", v)])?;Ok(json!({"path_id":"isothermal-300K","state_index":i+1,"state_variables":{"temperature":q(300.,"K"),"pressure":q(crate::lineage::scalar(reports,DomainType::Physics,"ideal_gas_pressure",&[("n_moles",1.),("temperature",300.),("volume",v)])?,"Pa"),"volume":q(v,"m3")},"heat":q(&w,"J"),"work":q(w,"J"),"basis":"one mole, cumulative from initial state","sign_convention":"positive heat into gas and work by gas"}))}).collect::<Result<Vec<_>>>()?)?;
    let mut states = Vec::new();
    for t in ts.clone().map(f64::from) {
        for i in 1..=10 {
            let v = f64::from(i) / 1000.;
            let pressure = crate::lineage::scalar(
                reports,
                DomainType::Physics,
                "ideal_gas_pressure",
                &[("n_moles", 1.), ("temperature", t), ("volume", v)],
            )?;
            states.push(json!([t, v, pressure]));
        }
    }
    b.asset(
        "equation_of_state",
        "table.json",
        json!({"units":["K","m3","Pa"],"columns":["T","V","p"],"rows":states}),
    )?;
    b.emit("equation_of_state","One mole ideal gas pV=RT",vec![json!({"substance":"ideal gas","phase":"gas","independent_variables":["temperature_K","volume_m3"],"property_table_resource":"table.json","domain":"250–350 K; 0.001–0.010 m3","thermodynamic_reference":"absolute pressure and temperature"})])?;
    b.emit("material_property","Ideal dry air density at standard atmospheric pressure",air_temperatures.iter().copied().map(|t|Ok(json!({"material":"dry air","grade":"ideal model M=0.02897 kg/mol","property":"mass density","value":q(crate::lineage::scalar(reports,DomainType::Chemistry,"gas_density",&[("p",101325.),("mw",0.02897),("t",t)])?,"kg/m3"),"temperature":q(t,"K"),"pressure":q(101325.,"Pa"),"method":"ideal gas equation"}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("optical_material","Vacuum propagation reference",(200..=1000).step_by(5).map(|w|json!({"material":"vacuum","wavelength":q(w as f64,"nm"),"refractive_index":1.,"extinction_coefficient":0.,"temperature":q(300.,"K"),"sign_convention":"n+i*k; exp(-i*omega*t)"})).collect())?;
    let coordinates = (0..=100).map(|i| f64::from(i) / 100.).collect::<Vec<_>>();
    let samples = harmonic(
        reports,
        &coordinates,
        1.,
        1.,
        std::f64::consts::FRAC_PI_2,
        0.,
    )?;
    let mut waves = json!({});
    for (key,period,amplitude,phase) in [("position_m",1.5,60.,std::f64::consts::FRAC_PI_2),
                                          ("time_s",5e-7,30.,0.)] {
        let coordinates:Vec<_> = (0..=8).map(|i| f64::from(i)*period/8.).collect();
        let out = harmonic(reports,&coordinates,1./period,amplitude,phase,0.)?;
        waves[key]=json!({"coordinate":coordinates,"electric_field_V_m":out.field("")?});
    }
    b.asset("electromagnetic_field","openstax-waves.json",waves)?;
    b.emit("electromagnetic_field","Plane wave in vacuum at t=0 with wavelength 1 m",coordinates.into_iter().enumerate().map(|(i,x)|{let value=samples.field(&format!("/{i}"))?;Ok(json!({"position":vec3([x,0.,0.],"m"),"time":q(0.,"s"),"real_field":vec3(json!([0.,value,0.]),"V/m"),"frame":xyz()}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("mechanical_test","Elastic uniaxial bar E=200 GPa, length 1 m, area 1 mm2",(0..=100).map(|i|{let dx=f64::from(i)*1e-5;Ok(json!({"specimen":"ideal elastic bar","geometry":"1 m long, 1 mm2 section","temperature":q(293.15,"K"),"force":q(polynomial_field(reports,&[0.,2e5],dx)?,"N"),"displacement":q(dx,"m"),"loading_rate":q(1e-5,"m/s")}))}).collect::<Result<Vec<_>>>()?)?;
    let mut tensors = Vec::new();
    // The second input pair uses the published Voigt bulk and shear moduli (GPa).
    for (name, lambda, mu) in [
        ("ideal isotropic solid", 40e9, 40e9),
        ("MTEX An0 Albite 2016 Voigt average", (63.0889 - 2. * 41.4333 / 3.) * 1e9, 41.4333e9),
    ] {
        let experiment = Experiment::new(DomainType::Physics, "isotropic_voigt_stiffness")
            .param("lambda", ParameterValue::Scalar(lambda))
            .param("mu", ParameterValue::Scalar(mu));
        let tensor = crate::lineage::Recorded::run(reports, &experiment)?.field("")?;
        tensors.push(json!({"material":name,"orientation":rotation(),"tensor":tensor,"kind":"stiffness","unit":unit("Pa"),"shear_convention":"Voigt xx yy zz yz xz xy, engineering shear strain"}));
    }
    b.emit("elasticity_tensor","Isotropic model and MTEX albite Voigt average",tensors)?;
    b.emit("transport_coefficients","Stokes-Einstein diffusion of 1 micrometre-radius spheres in constant viscosity fluid",ts.map(|t|Ok(json!({"material":"sphere radius 1 um; dynamic viscosity 0.001 Pa s","temperature":q(t as f64,"K"),"pressure":q(101325.,"Pa"),"coefficient":"translational diffusion","value":q(crate::lineage::scalar(reports,DomainType::Physics,"stokes_einstein_diffusivity",&[("kb",1.380649e-23),("t",t as f64),("viscosity",0.001),("radius",1e-6)])?,"m2/s"),"direction":"isotropic"}))).collect::<Result<Vec<_>>>()?)?;
    // Published coefficients at the 0.735 N baseline. The two heavier
    // loads are held out; their measured forces are used only in the audit.
    let mut forces = Vec::new();
    for (surface, mu_static, mu_kinetic) in [
        ("thin wood",0.370,0.219),("thick wood",0.388,0.230),
        ("thick felt",0.513,0.344),("thin felt",0.463,0.384),
    ] {
        for normal in [5.635,10.535] {
            let force = |reports: &mut dyn std::io::Write, coefficient| crate::lineage::scalar(
                reports,DomainType::Physics,"coulomb_friction_force",&[("normal",normal),("coefficient",coefficient)]);
            forces.push(json!({"surface":surface,"load_N":normal,
                "peak_static_N":force(reports,mu_static)?,"mean_kinetic_N":force(reports,mu_kinetic)?}));
        }
    }
    b.asset("tribology_measurement","block-on-paper.json",json!({"trials":forces}))?;
    b.emit("tribology_measurement","Dry sliding with ideal constant Coulomb coefficient",(1..=50).map(|n|json!({"material_a":"model block","material_b":"model plane","lubricant":"none","load":q(n as f64,"N"),"speed":q(0.1,"m/s"),"temperature":q(293.15,"K"),"geometry":"flat on flat","friction_coefficient":0.3})).collect())?;
    let mut circuits = Vec::new();
    for (prefix,voltage,nodes,resistors) in [
        ("",10.,vec!["in","out","0"],vec![1000.,1000.]),
        ("openstax-",12.,vec!["in","a","b","0"],vec![1.,6.,13.])
    ] {
        let mut components=json!({});
        let mut connections=json!({});
        let series=Experiment::new(DomainType::Physics,"electronics::circuits::series_resistance")
            .param("resistors",ParameterValue::Vector(resistors.clone()));
        let resistance=crate::lineage::Recorded::run(reports,&series)?.field("")?;
        let ohms=resistance["value"].as_f64().ok_or("expected equivalent resistance")?;
        let current=crate::lineage::scalar(reports,DomainType::Physics,"ohm_current",&[("v",voltage),("r",ohms)])?;
        let amperes=current["value"].as_f64().ok_or("expected series current")?;
        let mut parameters=json!({"equivalent_resistance":q(resistance,"ohm"),"current":q(current,"A")});
        for (i,r) in resistors.iter().copied().enumerate() {
            let key=format!("R{}",i+1);
            components[&key]=json!({"ohm":r});
            connections[&key]=json!([nodes[i],nodes[i+1]]);
            let drop=crate::lineage::scalar(reports,DomainType::Physics,"ohm_voltage",&[("i",amperes),("r",r)])?;
            parameters[&format!("drop_{key}")]=q(drop,"V");
        }
        let file=|name:&str| format!("{prefix}{name}.json");
        for (key,data) in [("nodes",json!(nodes)),("components",components),("connections",connections),("sources",json!({"dc":{"nodes":["in","0"],"V":voltage}}))] {
            b.asset("circuit_network",&file(key),data)?;
        }
        circuits.push(json!({"nodes_resource":file("nodes"),"components_resource":file("components"),"connections_resource":file("connections"),"sources_resource":file("sources"),"parameters":parameters,"ground_node":"0"}));
    }
    b.emit("circuit_network","Unloaded divider and OpenStax three-resistor series example",circuits)?;
    b.asset(
        "fluid_flow_field",
        "mesh.json",
        json!({"position_m":[0,0,0],"sampling":"channel centreline at inlet"}),
    )?;
    b.asset(
        "fluid_flow_field",
        "boundary.json",
        json!({"plate_separation_m":0.002,"wall_velocity_m_s":0,"pressure_gradient_Pa_m":-2000}),
    )?;
    let velocity = crate::lineage::scalar(
        reports,
        DomainType::Physics,
        "plane_poiseuille_velocity",
        &[
            ("y", 0.),
            ("gap", 0.002),
            ("pressure_gradient", -2000.),
            ("viscosity", 0.001),
        ],
    )?;
    b.emit("fluid_flow_field","Steady plane Poiseuille flow at channel centreline",vec![json!({"mesh_resource":"mesh.json","time":q(0.,"s"),"density":q(1000.,"kg/m3"),"velocity":vec3(json!([velocity,0.,0.]),"m/s"),"pressure":q(101325.,"Pa"),"viscosity":q(0.001,"Pa s"),"boundary_conditions_resource":"boundary.json"})])?;

    b.emit("quantum_spectrum","Hydrogenic Coulomb levels, infinite nuclear mass, including spin degeneracy",(1u32..=100).map(|n| {
        let level = Experiment::new(DomainType::Physics,"hydrogen_level_degeneracy").param("n",ParameterValue::Integer(n.into()));
        let degeneracy = crate::lineage::Recorded::run(reports,&level)?.field("")?;
        Ok(json!({"system":"hydrogenic Z=1","level":format!("n={n}"),"energy":q(crate::lineage::scalar(reports, DomainType::Physics, "hydrogen_energy_level", &[("n", f64::from(n))])?,"eV"),"energy_zero":"ionization threshold","degeneracy":degeneracy,"quantum_numbers":{"n":n}}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("electrical_component_curve","Ideal 100 ohm resistor at fixed temperature",(-100..=100).map(|i|{let v=f64::from(i)/10.;Ok(json!({"component":"ideal 100 ohm resistor","conditions":"293.15 K, no self heating","voltage":q(v,"V"),"current":q(crate::lineage::scalar(reports, DomainType::Physics, "ohm_current", &[("v", v), ("r", 100.)])?,"A"),"terminal_convention":"passive sign convention"}))}).collect::<Result<Vec<_>>>()?)
}
