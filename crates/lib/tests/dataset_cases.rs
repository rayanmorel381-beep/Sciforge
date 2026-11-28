use sciforge_parser::json::document::Value;
use std::path::PathBuf;

fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/dataset_cases")
}

fn fixture(name: &str) -> Value {
    sciforge_parser::json::document::from_slice(&std::fs::read(directory().join(name)).unwrap()).unwrap()
}

#[cfg(feature = "meteorology")]
mod sounding {
    use super::*;
    use sciforge_lib::meteorology::sounding::sounding_energy;

    fn column(rows: &[&str], binding: &Value) -> Result<Vec<f64>, String> {
        let variable = binding["variable"].as_str().unwrap();
        let index = ["PRES", "HGHT", "TEMP", "DWPT"]
            .iter()
            .position(|name| *name == variable)
            .ok_or("unknown sounding column")?;
        let conversion = &binding["conversion"];
        let count = match binding["select"].as_str() {
            Some("first") => 1,
            Some("column") => rows.len(),
            _ => return Err("unsupported sounding selector".into()),
        };
        rows.iter()
            .take(count)
            .map(|line| {
                let field = line.get(index * 7..(index + 1) * 7).unwrap_or("").trim();
                let value = field
                    .parse::<f64>()
                    .map_err(|_| format!("missing or invalid {variable}"))?;
                Ok(value * conversion["scale"].as_f64().unwrap()
                    + conversion["offset"].as_f64().unwrap())
            })
            .collect()
    }

    fn energy(rows: &[&str], binding: &Value) -> Result<(f64, f64), String> {
        let args = &binding["arguments"];
        let p = column(rows, &args["p"])?;
        let z = column(rows, &args["z"])?;
        let t = column(rows, &args["environment_k"])?;
        let dew = column(rows, &args["dewpoint_k"])?;
        if p.windows(2).any(|w| w[0] <= w[1]) {
            return Err("pressure must strictly decrease".into());
        }
        sounding_energy(&p, &z, &t, *dew.first().ok_or("missing initial dewpoint")?)
            .ok_or_else(|| "invalid heights, temperatures or parcel inputs".into())
    }

    #[test]
    fn norman_complete_moist_ascent() {
        use sciforge_lib::meteorology::sounding::parcel_profile;
        let manifest = fixture("sounding_manifest.json");
        let binding = &manifest["operation_bindings"][0];
        let source = std::fs::read_to_string(
            directory().join(manifest["resources"][0]["path"].as_str().unwrap()),
        )
        .unwrap();
        // The 1000 hPa row has no thermometer reading; 966 hPa is the launch level.
        let rows: Vec<_> = source
            .lines()
            .skip_while(|line| !line.starts_with("  966.0"))
            .collect();
        assert_eq!(rows.len(), 70);
        let args = &binding["arguments"];
        let p = column(&rows, &args["p"]).unwrap();
        let t = column(&rows, &args["environment_k"]).unwrap();
        let td = column(&rows, &args["dewpoint_k"]).unwrap();
        let profile = parcel_profile(&p, t[0], td[0]).unwrap();
        assert_eq!(profile.len(), rows.len());
        for (pressure, expected) in [
            (92500., 292.958860),
            (50000., 268.986672),
            (10000., 179.190447),
        ] {
            let level = p.iter().position(|v| *v == pressure).unwrap();
            assert!(
                (profile[level] - expected).abs() < 1e-4,
                "parcel temperature at {pressure} Pa: {}",
                profile[level]
            );
        }
        let (cape, cin) = energy(&rows, binding).unwrap();
        assert!((cape - 3098.671599).abs() < 0.01, "CAPE {cape}");
        assert!((cin + 3289.791979).abs() < 0.01, "CIN {cin}");
    }

    #[test]
    fn norman_observed_lower_layer() {
        let manifest = fixture("sounding_manifest.json");
        let binding = &manifest["operation_bindings"][0];
        let resource = &manifest["resources"][0];
        assert_eq!(binding["resource_id"], resource["id"]);
        assert_eq!(
            binding["operation"],
            "meteorology::sounding::sounding_energy"
        );
        let source =
            std::fs::read_to_string(directory().join(resource["path"].as_str().unwrap())).unwrap();
        let lines: Vec<_> = source
            .lines()
            .skip_while(|l| !l.starts_with("  966.0"))
            .take(2)
            .collect();
        let args = &binding["arguments"];
        assert_eq!(column(&lines, &args["p"]).unwrap(), [96600., 95300.]);
        assert_eq!(column(&lines, &args["z"]).unwrap(), [345., 462.]);
        assert_eq!(column(&lines, &args["dewpoint_k"]).unwrap(), [294.15]);
        let (cape, cin) = energy(&lines, binding).unwrap();
        assert_eq!(cape, 0.);
        assert!((cin + 0.66589557504332).abs() < 1e-9, "CIN {cin}");
        assert_eq!(
            energy(&[lines[1], lines[0]], binding).unwrap_err(),
            "pressure must strictly decrease"
        );
        assert_eq!(
            energy(&[&lines[0][..21], lines[1]], binding).unwrap_err(),
            "missing or invalid DWPT"
        );
        assert!(sounding_energy(&[96600., 95300.], &[345.], &[295.35, 294.55], 294.15).is_none());
    }
}

#[cfg(feature = "geology")]
#[test]
fn iasp91_crust_and_fluid_core() {
    use sciforge_lib::geology::seismic_rays::{Wave, iasp91};
    let source = include_str!("../src/geology/iasp91.tvel");
    let interface: Vec<Vec<f64>> = source
        .lines()
        .skip(2)
        .map(|row| {
            row.split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect::<Vec<f64>>()
        })
        .filter(|row| row[0] == 20.)
        .collect();
    assert_eq!(interface.len(), 2);
    for (wave, col, upper, lower) in [(Wave::P, 1, 5.8, 6.5), (Wave::S, 2, 3.36, 3.75)] {
        assert_eq!((interface[0][col], interface[1][col]), (upper, lower));
        let shells = iasp91(wave);
        assert!(shells.iter().all(|s| s.outer_km > s.inner_km));
        let boundary = shells
            .windows(2)
            .find(|w| w[0].inner_km == 6351. && w[1].outer_km == 6351.)
            .unwrap();
        assert_eq!(
            (boundary[0].velocity_km_s, boundary[1].velocity_km_s),
            (upper, lower)
        );
        let core = shells
            .iter()
            .find(|s| s.inner_km <= 3000. && s.outer_km > 3000.)
            .unwrap();
        match wave {
            Wave::S => assert_eq!(core.velocity_km_s, 0.),
            Wave::P => assert!(core.velocity_km_s > 0.),
        }
    }
}

#[cfg(feature = "maths")]
#[test]
fn linked_sparse_system() {
    use sciforge_lib::maths::sparse::{SparseMatrix, conjugate_gradient};
    let system = fixture("system.json");
    let linked = |key: &str| fixture(system[key].as_str().unwrap());
    let a = linked("matrix_resource");
    let vector = |key: &str| {
        linked(key)["values"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect::<Vec<_>>()
    };
    let b = vector("rhs_resource");
    let expected = vector("solution_resource");
    let rows = system["rows"].as_u64().unwrap() as usize;
    let cols = system["columns"].as_u64().unwrap() as usize;
    assert_eq!(a["shape"], sciforge_parser::json::document::json!([rows, cols]));
    assert_eq!((b.len(), expected.len()), (rows, cols));
    assert_eq!(a["implicit_value"], 0);
    assert_eq!(a["duplicate_policy"], "reject");
    let base = a["index_base"].as_u64().unwrap();
    let coords = a["coordinates"].as_array().unwrap();
    let values = a["values"].as_array().unwrap();
    assert_eq!(coords.len(), values.len());
    let mut seen = std::collections::HashSet::new();
    let mut entries = Vec::new();
    for (coord, value) in coords.iter().zip(values) {
        let index = |d: usize| coord[d].as_u64().unwrap().checked_sub(base).unwrap() as usize;
        let (r, c) = (index(0), index(1));
        assert!(r < rows && c < cols && seen.insert((r, c)));
        entries.push((r, c, value.as_f64().unwrap()));
    }
    let matrix = SparseMatrix::from_triplets(rows, cols, &mut entries);
    let x = conjugate_gradient(&matrix, &b, 1e-12, 10);
    for (v, e) in x.iter().zip(expected) {
        assert!((v - e).abs() < 1e-12);
    }
    for (v, e) in matrix.mul_vec(&x).iter().zip(b) {
        assert!((v - e).abs() < 1e-12);
    }
}

#[cfg(feature = "biology")]
#[test]
fn synchronized_horizontal_impulse() {
    use sciforge_lib::biology::biomechanics::gait::impulse;
    let motion = fixture("kinematics.json");
    let plate = fixture("force_plate.json");
    let motion = motion.as_array().unwrap();
    let plate = plate.as_array().unwrap();
    assert_eq!(motion.len(), 3);
    assert_eq!(motion.len(), plate.len());
    let mut times = Vec::new();
    let mut x = Vec::new();
    for (m, f) in motion.iter().zip(plate) {
        for field in ["trial", "instant", "frame"] {
            assert_eq!(m[field], f[field]);
        }
        assert_eq!(m["position"]["unit"]["symbol"], "m");
        assert_eq!(f["force"]["unit"]["symbol"], "N");
        assert_eq!(f["force"]["components"][0], 2);
        times.push(
            m["instant"]["epoch"]
                .as_str()
                .unwrap()
                .parse::<f64>()
                .unwrap(),
        );
        x.push(m["position"]["components"][0].as_f64().unwrap());
    }
    let velocity = |i: usize| (x[i + 1] - x[i]) / (times[i + 1] - times[i]);
    let dt = (times[2] - times[0]) / 2.;
    let measured = impulse(plate[1]["force"]["components"][0].as_f64().unwrap(), dt);
    let momentum_change = 2. * (velocity(1) - velocity(0));
    assert_eq!(measured, 2.);
    assert_eq!(measured, momentum_change);
}
