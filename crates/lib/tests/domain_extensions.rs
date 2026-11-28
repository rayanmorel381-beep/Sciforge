#![cfg(all(
    feature = "astronomy",
    feature = "chemistry",
    feature = "geology",
    feature = "meteorology",
    feature = "physics"
))]
use sciforge_lib::{
    astronomy::wcs::TanWcs,
    chemistry::molecular::graph::Molecule,
    geology::{miniseed, stationxml},
    maths::complex::Complex,
    meteorology::{observations, radar},
    physics::quantum::lindblad,
};

/// Emit one machine-readable row per measured operation even on a numerical mismatch.
fn reference(name: &str, expected: f64, absolute_tolerance: f64, operation: impl FnOnce() -> f64) {
    let start = std::time::Instant::now();
    let actual = std::hint::black_box(operation());
    let ns = start.elapsed().as_nanos();
    let passed = (actual - expected).abs() <= absolute_tolerance;
    println!("REF\t{name}\t{actual}\t{expected}\t{absolute_tolerance}\t{passed}\t{ns}");
    assert!(passed, "{name}: got {actual}, expected {expected}");
}

#[test]
fn tangent_projection() {
    let header = [
        "CTYPE1  = 'RA---TAN'",
        "CTYPE2  = 'DEC--TAN'",
        "CRVAL1  = 0",
        "CRVAL2  = 0",
        "CRPIX1  = 10",
        "CRPIX2  = 10",
        "CDELT1  = 1",
        "CDELT2  = 1",
        "END",
    ]
    .map(|s| format!("{s:80}"))
    .concat();
    let w = TanWcs::from_fits_header(header.as_bytes()).unwrap();
    reference("tan_ra_deg", 45., 1e-12, || {
        w.pixel_to_sky(10. + 1_f64.to_degrees(), 10.)[0]
    });
    reference("tan_pixel_x", 10. + 1_f64.to_degrees(), 1e-12, || {
        w.sky_to_pixel(45., 0.).unwrap()[0]
    });
    assert!(w.sky_to_pixel(180., 0.).is_none());
}
#[test]
fn molecular_search() {
    let mol = Molecule::from_smiles("CCO").unwrap();
    reference("smarts_atom_index", 2., 0., || {
        mol.find_smarts("C[N,O]").unwrap().unwrap()[1] as f64
    });
    assert!(mol.find_smarts("C#N").unwrap().is_none());
    let reversed = Molecule::from_smiles("OCC").unwrap();
    reference("fingerprint_jaccard", 1., 0., || {
        mol.circular_similarity(&reversed, 2)
    });
    assert!(mol.circular_similarity(&Molecule::from_smiles("COC").unwrap(), 2) < 1.);
    assert!(
        Molecule::from_smiles("c1ccccc1")
            .unwrap()
            .find_smarts("**")
            .unwrap()
            .is_some()
    );
}
#[test]
fn seismic_records() {
    let mut b = vec![0; 40];
    b[..3].copy_from_slice(b"MS\x03");
    b[4..8].copy_from_slice(&123456789u32.to_le_bytes());
    b[8..10].copy_from_slice(&2024u16.to_le_bytes());
    b[10] = 60;
    b[12] = 12;
    b[13] = 5;
    b[15] = 1;
    b[16..24].copy_from_slice(&40f64.to_le_bytes());
    b[24] = 3;
    b[28..32].copy_from_slice(&0x4f6bd74bu32.to_le_bytes());
    b[33] = 5;
    b[36] = 6;
    b.extend(b"FDSN:");
    b.extend([253, 255, 5, 0, 255, 127]);
    reference("mseed_signed_sample", -3., 0., || {
        miniseed::read_record(&b).unwrap().0.samples[0]
    });
    assert_eq!(miniseed::read_record(&b).unwrap().0.nanosecond, 123456789);
    b[42] ^= 1;
    assert!(miniseed::read_record(&b).is_err());
    let xml = r#"<FDSNStationXML><Network code="XX"><Station code="ABC"><Channel code="BHZ" locationCode=""><Response><InstrumentSensitivity><Value>1500</Value><Frequency>1</Frequency></InstrumentSensitivity></Response></Channel></Station></Network></FDSNStationXML>"#;
    reference("station_sensitivity", 1500., 0., || {
        stationxml::read_channels(xml).unwrap()[0]
            .sensitivity
            .unwrap()
    });
}
#[test]
fn weather_products() {
    let message = "METAR LFPG 121200Z 27015G25KT 9999 M02/M05 Q1013 TEMPO 30025KT";
    reference("metar_wind_m_s", 7.716666666666667, 1e-12, || {
        observations::metar(message).unwrap().wind_m_s.unwrap()
    });
    assert_eq!(observations::metar(message).unwrap().dewpoint_c, Some(-5.));
    reference("skew_t_profile_count", 2., 0., || {
        observations::skew_t_svg(&[(1000., 15., 10.), (850., 5., 2.)])
            .unwrap()
            .matches("<polyline")
            .count() as f64
    });
    let mut message = vec![0; 120];
    message[1] = 94;
    message[18..20].fill(255);
    message[31] = 94;
    message[111] = 60;
    message[60..62].copy_from_slice(&(-320i16).to_be_bytes());
    message[62..64].copy_from_slice(&5u16.to_be_bytes());
    message[64..66].copy_from_slice(&254u16.to_be_bytes());
    message.extend([255, 255, 0, 1, 0, 0, 0, 38, 0, 1, 255, 255, 0, 0, 0, 22]);
    message.extend([
        0, 16, 0, 0, 0, 2, 0, 0, 0, 0, 3, 232, 0, 1, 0, 2, 0, 10, 0, 5, 20, 37,
    ]);
    reference("nexrad_gate_code", 37., 0., || {
        f64::from(radar::level3(&message).unwrap().radials[0].gates[1])
    });
    reference("level3_dbz", -14.5, 1e-12, || {
        match radar::level3(&message).unwrap().physical_gate(37).unwrap() {
            radar::Gate::Value(v) => v,
            _ => f64::NAN,
        }
    });
    message.pop();
    assert!(radar::level3(&message).is_err());
}
#[test]
fn quantum_decay() {
    let z = Complex::zero();
    let o = Complex::one();
    let excited = [z, z, z, o];
    let collapse = vec![vec![z, o, z, z]];
    reference("lindblad_population", (-1f64).exp(), 1e-9, || {
        lindblad::evolve(2, &[z; 4], &excited, &collapse, 1., 100).unwrap()[3].re
    });
    let h = [z, o, o, z];
    reference("unitary_population", 1., 1e-7, || {
        lindblad::evolve(2, &h, &excited, &[], std::f64::consts::FRAC_PI_2, 100).unwrap()[0].re
    });
}

#[test]
fn steim_reference_records() {
    // EarthScope/libmseed test/data/reference-testdata-steim{1,2}.mseed3.
    let decode = |mut data: &[u8]| {
        let mut samples = Vec::new();
        while !data.is_empty() {
            let (r, rest) = miniseed::read_record(data).unwrap();
            samples.extend(r.samples);
            data = rest;
        }
        samples
    };
    let one = decode(include_bytes!("data/reference-steim1.mseed3"));
    let two = decode(include_bytes!("data/reference-steim2.mseed3"));
    assert_eq!(one.len(), 500);
    assert_eq!(two.len(), 499);
    assert_eq!(&one[..499], &two);
    let mut legacy = &include_bytes!("data/reference-steim2.mseed2")[..];
    let mut v2 = Vec::new();
    while !legacy.is_empty() {
        let (r, rest) = miniseed::read_record_v2(legacy).unwrap();
        v2.extend(r.samples);
        legacy = rest;
    }
    assert_eq!(v2, two);
    reference("steim2_last_sample", -556206270., 0., || {
        *decode(include_bytes!("data/reference-steim2.mseed3"))
            .last()
            .unwrap()
    });
}

#[test]
fn station_selection_and_response() {
    use sciforge_lib::geology::fdsn::Selection;
    let s = Selection {
        network: "XX",
        station: "AB",
        location: "",
        channel: "BH?",
        start: "2020-01-01",
        end: "2020-01-02",
    };
    let response=s.stations("https://example.invalid/fdsnws/station/1/query",|url|{
        assert!(url.contains("loc=--&cha=BH%3F"));assert!(url.ends_with("level=response&format=xml"));
        Ok::<_,()>(r#"<FDSNStationXML><Network code="XX"><Station code="AB"><Channel code="BHZ"><Response><InstrumentSensitivity><InputUnits><Name>M/S</Name></InputUnits><OutputUnits><Name>COUNTS</Name></OutputUnits></InstrumentSensitivity><Stage number="1"><PolesZeros><PzTransferFunctionType>LAPLACE (RADIANS/SECOND)</PzTransferFunctionType><NormalizationFactor>1</NormalizationFactor></PolesZeros><StageGain><Value>2</Value></StageGain></Stage></Response></Channel></Station></Network></FDSNStationXML>"#.into())
    }).unwrap();
    reference("station_corrected_velocity", 2., 1e-12, || {
        let c = stationxml::read_channels(&response).unwrap().remove(0);
        c.analog_response()
            .unwrap()
            .correct("BHZ", &[4., 0., -4., 0.], 1., 0.)
            .unwrap()
            .samples[0]
    });
}

#[test]
fn calibrated_domains() {
    use sciforge_lib::astronomy::timescales::*;
    let t = Tables {
        leaps: HISTORICAL_LEAPS,
        dut1: &[(57753, -0.4), (57754, 0.6)],
    };
    let utc = Utc {
        mjd: 57753,
        seconds: 86400.25,
    };
    reference("utc_leap_tai", 36.25, 1e-12, || {
        t.from_utc(utc, Scale::Tai).unwrap().seconds
    });
    for scale in [Scale::Tai, Scale::Tt, Scale::Ut1] {
        let back = t.to_utc(t.from_utc(utc, scale).unwrap(), scale).unwrap();
        assert_eq!(back.mjd, utc.mjd);
        assert!((back.seconds - utc.seconds).abs() < 1e-8);
    }
    for pr in ["TAN-SIP", "SIN", "ZEA", "ARC", "STG"] {
        let header = [
            format!("CTYPE1  = 'RA---{pr}'"),
            format!("CTYPE2  = 'DEC--{pr}'"),
            "CRVAL1  = 0".into(),
            "CRVAL2  = 0".into(),
            "CRPIX1  = 0".into(),
            "CRPIX2  = 0".into(),
            "A_ORDER = 2".into(),
            "B_ORDER = 2".into(),
            "A_2_0   = 0.1".into(),
            "END".into(),
        ]
        .map(|x| format!("{x:80}"))
        .concat();
        let w = TanWcs::from_fits_header(header.as_bytes()).unwrap();
        let [ra, dec] = w.pixel_to_sky(2., 1.);
        if pr == "TAN-SIP" {
            reference(
                "sip_ra",
                2.4f64.to_radians().atan().to_degrees(),
                1e-12,
                || w.pixel_to_sky(2., 1.)[0],
            );
        }
        let pix = w.sky_to_pixel(ra, dec).unwrap();
        assert!((pix[0] - 2.).abs() < 1e-8 && (pix[1] - 1.).abs() < 1e-8);
    }
    use sciforge_lib::geology::{drainage, seismic_rays::*};
    let (filled, route) =
        drainage::fill_and_route(3, 3, &[4., 4., 4., 4., 0., 3., 4., 4., 4.], 1., 1.).unwrap();
    reference("pit_spill_elevation", 3., 0., || {
        drainage::fill_and_route(3, 3, &[4., 4., 4., 4., 0., 3., 4., 4., 4.], 1., 1.)
            .unwrap()
            .0[4]
    });
    assert_eq!(filled[4], 3.);
    assert_eq!(route.downstream()[4], Some(5));
    reference("homogeneous_p_arrival", 100., 1e-7, || {
        turning_arrivals(
            &[Shell {
                outer_km: 1000.,
                inner_km: 0.,
                velocity_km_s: 10.,
            }],
            0.,
            60.,
        )[0]
        .time_s
    });
    // ObsPy TauPyModel("iasp91"), 10 km depth, 30 degree epicentral distance.
    reference("iasp91_direct_p_seconds", 368.7345094089297, 0.1, || {
        turning_arrivals(&iasp91(Wave::P), 10., 30.)[0].time_s
    });
    reference("iasp91_direct_s_seconds", 667.6449043197421, 0.1, || {
        turning_arrivals(&iasp91(Wave::S), 10., 30.)[0].time_s
    });
    let bulletin = observations::metar("KAAA 011200Z 1 1/2SM -TSRA BKN020CB").unwrap();
    assert_eq!(bulletin.weather, ["-TSRA"]);
    reference("metar_fractional_visibility_m", 2414.016, 1e-9, || {
        observations::metar("KAAA 011200Z 1 1/2SM -TSRA BKN020CB")
            .unwrap()
            .visibility_m
            .unwrap()
    });
    assert_eq!(bulletin.clouds[0].base_m, Some(609.6));
    let mut mol = Molecule::from_smiles("C1=CC=CC=C1[NH3+]").unwrap();
    mol.perceive_aromaticity();
    assert!(mol.find_smarts("c[N+]").unwrap().is_some());
    assert!(mol.find_smarts("[$(c[N+])]").unwrap().is_some());
    let chiral = Molecule::from_smiles("F[C@](Cl)(Br)I").unwrap();
    assert!(
        chiral
            .find_substructure(&Molecule::from_smiles("F[C@@](Br)(Cl)I").unwrap())
            .is_some()
    );
    assert!(
        chiral
            .find_substructure(&Molecule::from_smiles("F[C@@](Cl)(Br)I").unwrap())
            .is_none()
    );
}
#[test]
fn quantum_series() {
    let z = Complex::zero();
    let o = Complex::one();
    let decay = vec![vec![z, o, z, z]];
    reference("steady_ground_population", 1., 1e-12, || {
        lindblad::stationary_state(2, &[z; 4], &decay).unwrap()[0].re
    });
    reference(
        "driven_excited_population",
        1f64.sin().powi(2),
        1e-8,
        || {
            let obs = lindblad::driven_observables(
                2,
                |t| vec![z, Complex::new(2. * t, 0.), Complex::new(2. * t, 0.), z],
                &[o, z, z, z],
                &[],
                &[0., 0.5, 1.],
                100,
                &[vec![z, z, z, o]],
            )
            .unwrap();
            obs[2][0].re
        },
    );
    let path = lindblad::quantum_trajectory(&[z; 4], &[z, o], &decay, 0.1, 1, || 0.01).unwrap();
    assert_eq!(path[1], vec![o, z]);
}
#[test]
fn radar_volume_and_cascade() {
    let rays = radar::level2(include_bytes!("data/two_elevations.ar2v")).unwrap();
    assert_eq!(rays.len(), 2);
    assert_eq!(rays[1].elevation_number, 2);
    assert_eq!(rays[1].moments[1].name, "VEL");
    assert_eq!(
        rays[0].moments[0].gates[..2],
        [radar::Gate::Missing, radar::Gate::RangeFolded]
    );
    reference(
        "level2_reflectivity_dbz",
        10.,
        0.,
        || match radar::level2(include_bytes!("data/two_elevations.ar2v")).unwrap()[1].moments[0]
            .gates[3]
        {
            radar::Gate::Value(v) => v,
            _ => f64::NAN,
        },
    );
    let xml = r#"<FDSNStationXML><Network code="X"><Station code="A"><Channel code="BHZ"><Response><Stage number="1"><StageGain><Value>2</Value></StageGain></Stage><Stage number="2"><FIR><Symmetry>EVEN</Symmetry><NumeratorCoefficient>0.5</NumeratorCoefficient></FIR><Decimation><InputSampleRate>4</InputSampleRate></Decimation><StageGain><Value>3</Value></StageGain></Stage></Response></Channel></Station></Network></FDSNStationXML>"#;
    let c = stationxml::read_channels(xml).unwrap().remove(0);
    reference("stage_cascade_dc", 6., 1e-12, || {
        c.frequency_response(0.).unwrap().0
    });
    let (re, im) = c.frequency_response(1.).unwrap();
    assert!((re - 3.).abs() < 1e-12 && (im + 3.).abs() < 1e-12);
}

#[test]
fn ethanol_morgan_ids() {
    reference("morgan_ethanol_max_id", 4018048386., 0., || {
        f64::from(
            *Molecule::from_smiles("CCO")
                .unwrap()
                .morgan_counts(2)
                .unwrap()
                .keys()
                .next_back()
                .unwrap(),
        )
    });
    let fp = Molecule::from_smiles("CCO")
        .unwrap()
        .morgan_counts(2)
        .unwrap();
    assert_eq!(
        fp.keys().copied().collect::<Vec<_>>(),
        [
            864662311, 1535166686, 2245384272, 2246728737, 3542456614, 4018048386
        ]
    );
}

#[test]
fn stereo_query() {
    let target = Molecule::from_smiles("F[C@](Cl)(Br)I").unwrap();
    assert!(target.find_smarts("F[C@@](Br)(Cl)I").unwrap().is_some());
    assert!(target.find_smarts("F[C@](Br)(Cl)I").unwrap().is_none());
    let trans = Molecule::from_smiles("F/C=C/F").unwrap();
    assert!(
        trans
            .find_substructure(&Molecule::from_smiles(r"F\C=C/F").unwrap())
            .is_none()
    );
    assert!(trans.find_smarts(r"F\C=C\F").unwrap().is_some());
}

#[test]
fn morgan_ring_and_charge() {
    let b = Molecule::from_smiles("C1=CC=CC=C1")
        .unwrap()
        .morgan_counts(2)
        .unwrap();
    assert_eq!(
        b,
        std::collections::BTreeMap::from([(98513984, 6), (2763854213, 6), (3218693969, 6)])
    );
    assert_eq!(
        Molecule::from_smiles("[NH4+]")
            .unwrap()
            .morgan_counts(2)
            .unwrap(),
        std::collections::BTreeMap::from([(847680145, 1)])
    );
}

#[test]
fn transit_contacts_and_limb_darkening() {
    use sciforge_lib::astronomy::transit::{Orbit, Transit};
    let orbit = Orbit {
        periastron_epoch: 0.,
        period: 4.,
        semi_major_axis: 8.,
        eccentricity: 0.,
        inclination_rad: 88f64.to_radians(),
        argument_periastron_rad: std::f64::consts::FRAC_PI_2,
    };
    let model = Transit {
        radius_ratio: 0.15,
        u1: 0.4,
        u2: 0.2,
    };
    let curve = model
        .light_curve(orbit, &[0., 0.075, 0.083, 0.090, 2.])
        .unwrap();
    // Independent quadratic-limb-darkening fluxes from batman.
    for (&actual, expected) in curve.iter().zip([
        0.9735097979452751,
        0.9900363157910109,
        0.9972136763375661,
        1.,
        1.,
    ]) {
        assert!((actual - expected).abs() < 2e-8);
    }
    reference("transit_egress_flux", 0.9972136763375661, 2e-8, || {
        model.light_curve(orbit, &[0.083]).unwrap()[0]
    });
    let uniform = Transit {
        radius_ratio: 0.2,
        u1: 0.,
        u2: 0.,
    };
    assert!((uniform.flux_at_separation(0.).unwrap() - 0.96).abs() < 1e-14);
    assert_eq!(uniform.flux_at_separation(1.2).unwrap(), 1.);
    assert_eq!(
        Transit {
            radius_ratio: 2.,
            ..uniform
        }
        .flux_at_separation(0.5)
        .unwrap(),
        0.
    );
}
#[test]
fn coupled_reactions_and_energy() {
    use sciforge_lib::chemistry::kinetics::reactor::*;
    let mechanism = Mechanism {
        reference_temperature_k: 300.,
        species: ["A", "B", "C"]
            .into_iter()
            .zip([4000., 2000., 0.])
            .map(|(name, energy)| Species {
                name: name.into(),
                molar_cv: 20.,
                reference_energy: energy,
            })
            .collect(),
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
    let solve = || {
        mechanism
            .simulate(
                State {
                    concentrations: vec![1., 0., 0.],
                    temperature_k: 300.,
                },
                &[0., 0.5, 1.],
                0.0002,
            )
            .unwrap()
            .pop()
            .unwrap()
    };
    let state = solve();
    let a = (-1f64).exp();
    let b = a - (-2f64).exp();
    assert!((state.concentrations[0] - a).abs() < 5e-5);
    assert!((state.concentrations[1] - b).abs() < 5e-5);
    assert!((state.concentrations.iter().sum::<f64>() - 1.).abs() < 1e-10);
    reference(
        "adiabatic_reactor_temperature_k",
        300. + (4000. - 4000. * a - 2000. * b) / 20.,
        0.01,
        || solve().temperature_k,
    );
}
#[test]
fn variogram_and_station_maps() {
    use sciforge_lib::{geology::kriging::*, meteorology::analysis::*, spatial::*};
    let samples = [
        Sample {
            x: 0.,
            y: 0.,
            value: 10.,
        },
        Sample {
            x: 3.,
            y: 0.,
            value: 4.,
        },
        Sample {
            x: 1.,
            y: 2.,
            value: 7.,
        },
    ];
    let model = Variogram {
        shape: Shape::Spherical,
        nugget: 0.2,
        partial_sill: 2.,
        range: 4.,
    };
    let fit = OrdinaryKriging::new(&samples, model).unwrap();
    let grid = Grid {
        origin: [1., 0.75],
        spacing: [100., 1.],
        columns: 2,
        rows: 1,
    };
    // PyKrige OrdinaryKriging, identical sill, nugget and spherical range.
    reference(
        "ordinary_kriging_estimate",
        7.645584999903429,
        1e-12,
        || fit.at(1., 0.75).unwrap().value,
    );
    reference(
        "ordinary_kriging_variance",
        1.2467284535066208,
        1e-12,
        || fit.grid(grid).unwrap()[0].variance,
    );
    assert!(fit.at(3., 0.).unwrap().variance < 1e-12);
    assert!(local_grid(&samples, grid, model, 4., 2).unwrap()[1].is_none());
    let bins = empirical(&samples, 2., 2).unwrap();
    assert_eq!(bins, [None, Some((3, 9.))]);
    let station = [
        Sample {
            x: 0.,
            y: 0.,
            value: 10.,
        },
        Sample {
            x: 1.,
            y: 0.,
            value: 20.,
        },
    ];
    let at_origin = Grid {
        origin: [0., 0.],
        ..grid
    };
    reference("cressman_station_analysis", 13.75, 1e-12, || {
        interpolate(&station, at_origin, Weight::Cressman, 2., 2).unwrap()[0].unwrap()
    });
    let barns = interpolate(&station, at_origin, Weight::Barnes { length: 1. }, 2., 2).unwrap();
    let w = (-1f64).exp();
    assert!((barns[0].unwrap() - (10. + 20. * w) / (1. + w)).abs() < 1e-12);
    assert!(barns[1].is_none());
}
#[test]
fn maxwell_propagation_and_flux() {
    use sciforge_lib::{
        constants::{C, EPSILON_0, MU_0},
        physics::electrodynamics::fdtd::*,
    };
    let dt = 0.5 / C;
    let evolve = || {
        let mut g = YeeGrid::new(15, 15, 1., 1., dt, vec![1.; 225]).unwrap();
        g.step(&[Current {
            x: 7,
            y: 7,
            density: -EPSILON_0 / dt,
        }])
        .unwrap();
        g.step(&[]).unwrap();
        g
    };
    reference("yee_adjacent_electric_v_m", 0.25, 1e-12, || {
        evolve().electric_z()[7 * 15 + 8]
    });
    reference(
        "yee_transmitted_flux_w_m",
        1.25 * 0.25 * dt / MU_0,
        1e-14,
        || evolve().flux_x(7, 7, 8).unwrap(),
    );
    assert!(YeeGrid::new(5, 5, 1., 1., 1. / C, vec![1.; 25]).is_err());
    let mut material = vec![1.; 225];
    material[7 * 15 + 8] = 4.;
    let mut grid = YeeGrid::new(15, 15, 1., 1., dt, material).unwrap();
    grid.step(&[Current {
        x: 7,
        y: 7,
        density: -EPSILON_0 / dt,
    }])
    .unwrap();
    grid.step(&[]).unwrap();
    assert!((grid.electric_z()[7 * 15 + 8] - 0.0625).abs() < 1e-12);
    for _ in 0..140 {
        grid.step(&[]).unwrap();
    }
    assert!(grid.electric_z().iter().all(|v| v.abs() < 0.05));
}
