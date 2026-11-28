use sciforge_hub::engine::experience::{
    experiment::{DomainType, Experiment, ParameterValue},
    runner::{ExperimentRunner, RunOutput},
};

#[test]
fn miniseed_routes_decode_all_records_and_reject_invalid_bytes() {
    for (route, data) in [
        (
            "miniseed_samples",
            include_bytes!("data/reference-steim2.mseed3").as_slice(),
        ),
        (
            "miniseed_v2_samples",
            include_bytes!("data/reference-steim2.mseed2").as_slice(),
        ),
    ] {
        let experiment = Experiment::new(DomainType::Geology, route).param(
            "bytes",
            ParameterValue::IntVector(data.iter().copied().map(usize::from).collect()),
        );
        let RunOutput::Matrix(records) = ExperimentRunner.run(&experiment).unwrap() else {
            panic!("expected one row per record")
        };
        let samples: Vec<_> = records.into_iter().flatten().collect();
        assert_eq!(samples.len(), 499);
        assert_eq!(samples.last(), Some(&-556206270.));
        let numeric = Experiment::new(DomainType::Geology, route).param(
            "bytes",
            ParameterValue::Vector(data.iter().copied().map(f64::from).collect()),
        );
        assert!(
            matches!(ExperimentRunner.run(&numeric), Ok(RunOutput::Matrix(rows)) if rows.iter().flatten().eq(samples.iter()))
        );
        let bad = Experiment::new(DomainType::Geology, route)
            .param("bytes", ParameterValue::IntVector(vec![256]));
        assert!(
            ExperimentRunner
                .run(&bad)
                .unwrap_err()
                .to_string()
                .contains("255")
        );
    }
}

#[test]
fn numerical_workflows_run_by_name() {
    let transit = Experiment::new(DomainType::Astronomy, "flux_at_separation")
        .param("radius_ratio", ParameterValue::Scalar(0.1))
        .param("u1", ParameterValue::Scalar(0.))
        .param("u2", ParameterValue::Scalar(0.))
        .param("z", ParameterValue::Scalar(2.));
    assert!(matches!(
        ExperimentRunner.run(&transit),
        Ok(RunOutput::Scalar(1.))
    ));
    let welch = Experiment::new(DomainType::Maths, "welch_psd")
        .param("samples", ParameterValue::Vector(vec![2.; 16]))
        .param("sample_rate_hz", ParameterValue::Scalar(8.))
        .param("length", ParameterValue::Integer(8))
        .param("overlap", ParameterValue::Integer(4));
    let Ok(RunOutput::PairVec(spectrum)) = ExperimentRunner.run(&welch) else {
        panic!("missing spectrum")
    };
    assert_eq!(
        spectrum,
        vec![(0., 0.), (1., 0.), (2., 0.), (3., 0.), (4., 0.)]
    );
    let parcel = Experiment::new(DomainType::Meteorology, "parcel_profile")
        .param("pressure", ParameterValue::Vector(vec![100000., 90000.]))
        .param("temperature", ParameterValue::Scalar(295.))
        .param("dewpoint", ParameterValue::Scalar(285.));
    let Ok(RunOutput::Vector(profile)) = ExperimentRunner.run(&parcel) else {
        panic!("missing profile")
    };
    assert_eq!(profile.len(), 2);
    assert!((profile[0] - 295.).abs() < 1e-10 && profile[1] < profile[0]);
}

#[test]
fn observation_and_inventory_routes_return_json() {
    use sciforge_hub::api::routes::route;
    let metar = route(
        "meteorology",
        "metar",
        &["text=KAAA 011200Z 1 1/2SM -TSRA BKN020CB"],
    );
    let (_, obs) = metar.split_once(",result,").unwrap();
    sciforge_parser::json::parse_json(obs.as_bytes()).unwrap();
    assert!(obs.contains(r#""station":"KAAA""#) && obs.contains(r#""pressure_hpa":null"#));
    let inventory = route(
        "geology",
        "read_channels",
        &[
            r#"xml=<FDSNStationXML><Network code="XX"><Station code="ABC"><Channel code="BHZ"></Channel><Channel code="BHN"></Channel></Station></Network></FDSNStationXML>"#,
        ],
    );
    let (_, channels) = inventory.split_once(",result,").unwrap();
    sciforge_parser::json::parse_json(channels.as_bytes()).unwrap();
    assert!(channels.contains(r#""channel_index":1"#));
    assert!(channels.find("BHZ").unwrap() < channels.find("BHN").unwrap());
    let svg = route(
        "meteorology",
        "skew_t_svg",
        &["profile=[[1000,15,10],[850,5,2]]"],
    );
    sciforge_parser::json::parse_json(svg.split_once(",result,").unwrap().1.as_bytes()).unwrap();
}

#[test]
fn lomb_scargle_accepts_optional_uncertainties() {
    for sigma in [None, Some(vec![1., 2., 1., 1., 2.])] {
        let times = vec![0., 0.25, 0.5, 0.75, 1.1];
        let values = times
            .iter()
            .map(|t| (t * std::f64::consts::TAU).sin())
            .collect();
        let mut experiment = Experiment::new(DomainType::Maths, "lomb_scargle")
            .param("times", ParameterValue::Vector(times))
            .param("values", ParameterValue::Vector(values))
            .param("frequencies", ParameterValue::Vector(vec![1.]));
        if let Some(s) = sigma {
            experiment = experiment.param("sigma", ParameterValue::Vector(s));
        }
        let RunOutput::Vector(power) = ExperimentRunner.run(&experiment).unwrap() else {
            panic!("expected periodogram")
        };
        assert!((power[0] - 1.).abs() < 1e-12);
    }
}

#[test]
fn domain_parameter_errors_reach_the_caller() {
    use sciforge_hub::api::routes::route;
    for (domain, operation, parameter, expected) in [
        ("astronomy", "gravitational_force", "m1", "scalar"),
        ("biology", "territory_size", "body_mass", "scalar"),
        ("chemistry", "fick_first_law", "d", "scalar"),
        ("geology", "half_life", "lambda", "scalar"),
        ("maths", "mean", "data", "vector"),
        ("meteorology", "relative_humidity", "e", "scalar"),
        ("physics", "ohm_current", "v", "scalar"),
        ("physics", "apply_gate", "gate", "matrix"),
    ] {
        let missing = route(domain, operation, &[]);
        assert!(
            missing.contains(&format!("missing parameter: {parameter}")),
            "{missing}"
        );
        let wrong = route(domain, operation, &[&format!("{parameter}=invalid")]);
        assert!(wrong.contains(&format!("expected {expected}")), "{wrong}");
        let unknown = route(domain, "unregistered", &[]);
        assert!(
            unknown.contains("unknown function: unregistered"),
            "{unknown}"
        );
    }
}
