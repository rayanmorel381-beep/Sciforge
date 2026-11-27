use crate::{Result, generate::*};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    let taxon = "NCBITaxon:3702";
    b.write("taxonomic_reference","compiled","NCBI Taxonomy 3702: accepted species and selected basionym",vec![json!({"taxon_id":taxon,"accepted_name":"Arabidopsis thaliana","rank":"species","synonyms":["Arabis thaliana L., 1753"],"reference_version":"NCBI Taxonomy Browser, taxid 3702; consulted 2026-11-27"})])?;
    let day = |i: u32| format!("2020-04-{i:02}");
    let mut samples = vec![];
    let mut obs = vec![];
    let design = Experiment::new(DomainType::Maths, "modular_progression")
        .param("first", ParameterValue::Integer(7))
        .param("step", ParameterValue::Integer(7))
        .param("modulus", ParameterValue::Integer(11))
        .param("count", ParameterValue::Integer(24));
    let design = crate::lineage::Recorded::run(reports,&design)?;
    let counts=design.output().as_array().ok_or("expected quadrat counts")?.iter().map(|n|n.as_u64().ok_or("invalid count")).collect::<std::result::Result<Vec<_>,_>>()?;
    for index in 0..counts.len() {
        let i = u32::try_from(index + 1)?;
        let id = format!("virtual-quadrat-{i}");
        samples.push(json!({"sample_id":id,"taxon_id":taxon,"abundance":q(design.field(&format!("/{index}"))?,"individuals"),"effort":q(10.,"min"),"surveyed_extent":q(1.,"m2")}));
        obs.push(json!({"event_id":id,"site":"model garden","date":day(i),"taxon_id":taxon,"method":"complete enumeration of simulated quadrat","detection":crate::lineage::formatted(design.field(&format!("/{index}"))?,json!({"kind":"presence_from_count"}))?}));
    }
    b.emit(
        "abundance_sample",
        "Deterministic virtual quadrats; count=(7*plot index) mod 11",
        samples,
    )?;
    let mut islands = Vec::new();
    for (island, counts) in crate::public_controls::PALMER_ISLANDS {
        let richness = Experiment::new(DomainType::Biology, "species_richness")
            .param("abundances", ParameterValue::Vector(counts.to_vec()));
        let observed = crate::lineage::Recorded::run(reports, &richness)?.field("")?;
        islands.push(json!({"island":island,"records_by_species":counts.to_vec(),"observed_species":observed}));
    }
    b.asset("ecological_observation", "palmer-islands.json", json!({
        "species":["Adelie","Chinstrap","Gentoo"],"survey":"Palmer Archipelago 2007-2009",
        "source":crate::public_controls::PALMER_SOURCE,"islands":islands
    }))?;
    b.emit(
        "ecological_observation",
        "Presence from corresponding virtual quadrat counts",
        obs,
    )?;
    b.emit("biodiversity_traits","Prescribed rosette diameter trajectory; illustrative model, no observed plant",(1..=24).map(|i|Ok(json!({"taxon_id":taxon,"trait":"virtual rosette diameter","value":q(polynomial_field(reports,&[0.01,0.001],i as f64)?,"m"),"life_stage":format!("vegetative model day {i}"),"method":"prescribed linear diameter increase"}))).collect::<Result<Vec<_>>>()?)?;
    // Days from puffy white to peak, 2018-2022 at the Tidal Basin.
    let median = Experiment::new(DomainType::Maths,"median")
        .param("data",ParameterValue::Vector(vec![4.,3.,4.,2.,2.]));
    let fit = crate::lineage::Recorded::run(reports,&median)?;
    let lag = fit.output().as_f64().ok_or("missing phenology median lag")?;
    let mut seasons = Vec::new();
    for (year,puffy) in [(2023,18.),(2024,15.),(2025,23.),(2026,22.)] {
        seasons.push(json!({"year":year.to_string(),"puffy_white_march_day":puffy,
            "predicted_peak_march_day":polynomial_field(reports,&[lag,1.],puffy)?}));
    }
    b.asset("phenology_event","tidal-basin.json",json!({"median_lag_days":fit.field("")?,"seasons":seasons}))?;
    b.emit("phenology_event","Virtual degree-day threshold 100 K d above 5 Celsius at constant daily mean temperature",(10..=25).map(|t|{let days=crate::lineage::scalar(reports, DomainType::Biology, "thermal_threshold_days", &[("daily_mean_temp", t as f64), ("base_temp", 5.),("threshold",100.)])?;let date=crate::lineage::formatted(days,json!({"kind":"calendar_day","year":2020,"month":4}))?;Ok(json!({"taxon_id":taxon,"site":format!("virtual chamber {t} Celsius"),"event":"model thermal threshold crossing","observed_from":date,"observed_until":date}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("ecological_interactions","Hypothetical plant-herbivore food-web edge",vec![json!({"source_taxon":"Pieris rapae","target_taxon":"Arabidopsis thaliana","interaction":"herbivory","direction":"consumer to resource","site":"model garden","period":"model spring","evidence":"prescribed simulation edge"})])?;
    b.emit("population_time_series","Continuous exponential population model with r=0.02 per day",(0..=100).map(|i|Ok(json!({"population":"model population","instant":time(i,"elapsed days"),"abundance":q(crate::lineage::scalar(reports, DomainType::Biology, "exponential_growth", &[("n0", 100.), ("r", 0.02), ("t", i as f64)])?,"individual equivalents"),"method":"exponential expectation","protocol_version":"1","uncertainty":unc(0.,"individual equivalents","deterministic parameters")}))).collect::<Result<Vec<_>>>()?)?;
    // First six observed fixes in the adehabitatLT vignette's Brock trajectory.
    let fixes = [("1993-07-01",[699889.,3161559.]),("1993-07-03",[700046.,3161541.]),
        ("1993-07-06",[698840.,3161033.]),("1993-07-07",[699809.,3161496.]),
        ("1993-07-08",[698627.,3160941.]),("1993-07-09",[698719.,3160989.])];
    let mut steps = Vec::new();
    for pair in fixes.windows(2) {
        let ((start,a),(end,b)) = (pair[0],pair[1]);
        let experiment = Experiment::new(DomainType::Biology,"euclidean_distance")
            .param("a",ParameterValue::Vector(a.to_vec())).param("b",ParameterValue::Vector(b.to_vec()));
        let distance = crate::lineage::Recorded::run(reports,&experiment)?.field("")?;
        steps.push(json!({"start_date":start,"end_date":end,"start_xy_m":a.to_vec(),"end_xy_m":b.to_vec(),"distance_m":distance}));
    }
    b.asset("movement_track","brock-steps.json",json!({"track":"Brock","steps":steps}))?;
    b.emit("movement_track","Constant-speed circular movement, radius 10 m and period 60 s",(0..=120).map(|i|{let a=std::f64::consts::TAU*i as f64/60.;Ok(json!({"track_id":"virtual-loop","instant":time(i,"elapsed seconds"),"position":vec3(cylindrical(reports,10.,a)?,"m"),"frame":xyz(),"accuracy":q(0.,"m"),"publishable_resolution":q(0.001,"m"),"quality":quality()}))}).collect::<Result<Vec<_>>>()?)?;
    // Parallel-axis theorem expressed in units of segment length:
    // k_endpoint/L = hypot(k_com/L, d_endpoint/L).
    let mut segments = Vec::new();
    for (segment,centre,proximal,distal) in [
        ("hand",0.298,0.506,0.494),
        ("forearm",0.303,0.43,0.57),
        ("upper arm",0.322,0.436,0.564),
        ("forearm and hand",0.468,0.682,0.318),
        ("upper extremity",0.368,0.53,0.47),
        ("foot",0.475,0.5,0.5),
        ("leg",0.302,0.433,0.567),
        ("thigh",0.323,0.433,0.567),
        ("lower extremity",0.326,0.447,0.553),
        ("head",0.495,1.0,0.0),
        ("trunk",0.406,0.495,0.505),
        ("head arms trunk to joint",0.496,0.626,0.374),
        ("head arms trunk to mid-rib",0.903,1.142,-0.142),
    ] {
        let mut row = json!({"segment":segment});
        for (axis,distance) in [("proximal",proximal),("distal",distal)] {
            let exp=Experiment::new(DomainType::Biology,"euclidean_distance")
                .param("a",ParameterValue::Vector(vec![centre,distance])).param("b",ParameterValue::Vector(vec![0.,0.]));
            row[axis]=crate::lineage::Recorded::run(reports,&exp)?.field("")?;
        }
        segments.push(row);
    }
    b.asset("anthropometric_segments","dempster-radii.json",json!({"segments":segments}))?;
    b.emit("anthropometric_segments","Idealized uniform slender segment rotating about its centre; inertia in kg m2",(1..=20).map(|i|{let l=0.2+0.01*i as f64;let experiment = Experiment::new(DomainType::Biology,"slender_segment_properties")
        .param("length",ParameterValue::Scalar(l)).param("linear_density",ParameterValue::Scalar(5.));
        let output = crate::lineage::Recorded::run(reports,&experiment)?;
        let centre = output.field("/1")?;
        let inertia = output.field("/2")?;
        Ok(json!({"model":"slender rod aligned with x, linear density 5 kg/m","segment":format!("rod-{i}"),"length":q(l,"m"),"mass":q(output.field("/0")?,"kg"),"centre_of_mass":vec3(json!([centre,0.,0.]),"m"),"inertia_origin":vec3(json!([centre,0.,0.]),"m"),"inertia_tensor":array(&[3,3],json!([0.,0.,0.,0.,inertia,0.,0.,0.,inertia])),"frame":xyz()}))}).collect::<Result<Vec<_>>>()?)?;
    let coordinates = (0..=500).map(|i| f64::from(i) / 100.).collect::<Vec<_>>();
    let samples = harmonic(reports, &coordinates, 1., 20., 0., 95.)?;
    b.emit("physiological_series","Ideal periodic pressure waveform, baseline 95 mmHg and amplitude 20 mmHg",coordinates.into_iter().enumerate().map(|(i,t)|{let value=samples.field(&format!("/{i}"))?;Ok(json!({"variable":"model arterial pressure","value":q(value,"mmHg"),"instant":time(t,"elapsed seconds"),"sensor":"virtual transducer","site":"single model compartment","quality":quality()}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("biostatistical_cohort_summary","Mean and population SD across 24 simulated quadrat counts",vec![{let counts=counts.iter().map(|&count|count as f64).collect::<Vec<_>>();let mut statistic = |operation| crate::lineage::Recorded::run(reports,&Experiment::new(DomainType::Maths,operation).param("data",ParameterValue::Vector(counts.clone())));let mean=statistic("mean")?.field("")?;let sd=statistic("std_dev")?.field("")?;json!({"group":"virtual quadrats","population_definition":"all 24 quadrats in model garden","sample_size":24,"variable":"plant count","estimate":q(mean,"individuals"),"estimator":"arithmetic mean","dispersion":unc(sd,"individuals","population standard deviation"),"denominator":24})}])?;

    for (profile, file) in [
        ("biomechanics_force_plate", "force_plate.json"),
        ("biomechanics_kinematics", "kinematics.json"),
    ] {
        b.write(
            profile,
            "simulated",
            "SciForge synthetic horizontal impulse, synchronized laboratory frame",
            fixture(file)?.as_array().ok_or("trial rows")?.clone(),
        )?;
    }
    let rows=(0..=100).map(|i|{let s=f64::from(i)/10.;let v=crate::lineage::scalar(reports, DomainType::Biology, "michaelis_menten", &[("s", s), ("vmax", 1.), ("km", 1.)])?;Ok(json!({"enzyme":"ideal single-substrate catalyst","substrate":"model substrate","substrate_concentration":q(s,"mmol/L"),"initial_rate":q(v,"mmol/L/s"),"temperature":q(298.15,"K"),"ph":7.,"replicate":1,"normalization":"per solution volume; Vmax=1 mmol/L/s, Km=1 mmol/L"}))}).collect::<Result<Vec<_>>>()?;
    b.emit(
        "enzyme_kinetics",
        "Isothermal Michaelis-Menten initial rates",
        rows,
    )
}
