//! Offline integrity and expiry checks; network metadata is collected by Actions.
use crate::{Result, generate::hash};
use chrono::{DateTime, Utc};
use sciforge_hub::api::document::Value;
use std::{collections::BTreeMap, fs, path::Path};
// Published paths stay stable while the generator builds entirely from source inputs.
const REFERENCE_INPUTS: &[(&str, &[u8])] = &[
    ("epsg-7030.json", include_bytes!("reference_inputs/epsg-7030.json")),
    ("jpl-table1.json", include_bytes!("reference_inputs/jpl-table1.json")),
    ("leap-seconds.list", include_bytes!("reference_inputs/leap-seconds.list")),
    ("leapseconds", include_bytes!("reference_inputs/leapseconds")),
    ("opencv-gaussian.json", include_bytes!("reference_inputs/opencv-gaussian.json")),
    ("public-records.json", include_bytes!("reference_inputs/public-records.json")),
    ("upstream.json", include_bytes!("reference_inputs/upstream.json")),
];

pub fn publish_references(root: &Path) -> Result<()> {
    use std::io::Write;
    let directory = root.join("references");
    fs::create_dir_all(&directory)?;
    for &(name, bytes) in REFERENCE_INPUTS {
        let path = directory.join(name);
        match fs::read(&path) {
            Ok(previous) if previous == bytes => continue,
            Ok(_) => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(error.into()),
        }
        let mut staged = tempfile::NamedTempFile::new_in(&directory)?;
        staged.write_all(bytes)?;
        staged.persist(path)?;
    }
    check_published_references(root)
}

pub fn check_published_references(root: &Path) -> Result<()> {
    let directory = root.join("references");
    if fs::read_dir(&directory)?.count() != REFERENCE_INPUTS.len() {
        return Err("unexpected published reference inventory".into());
    }
    for &(name, bytes) in REFERENCE_INPUTS {
        if fs::read(directory.join(name))? != bytes {
            return Err(format!("published reference differs: {name}").into());
        }
    }
    Ok(())
}

fn source_path(name: &str) -> Result<std::path::PathBuf> {
    let dataset = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Some(file) = name.strip_prefix("dataset/references/") {
        if !REFERENCE_INPUTS.iter().any(|(name, _)| *name == file) { return Err("unknown reference input".into()); }
        return Ok(dataset.join("src/reference_inputs").join(file));
    }
    let (base, relative) = match name.strip_prefix("dataset/") {
        Some(path) => (dataset.to_owned(), path),
        None => (dataset.join("../sciforge"), name),
    };
    let root = base.canonicalize()?;
    let path = root.join(relative).canonicalize()?;
    if !path.starts_with(root) { return Err("source outside checkout".into()); }
    Ok(path)
}
pub fn check() -> Result<()> {
    let pins: BTreeMap<String, String> =
        sciforge_hub::api::document::from_str(include_str!("contracts/local.json"))?;
    let mut faults = Vec::new();
    for (name, expected) in &pins {
        let path = source_path(name)?;
        if hash(&fs::read(path)?) != *expected {
            faults.push(format!("source integrity: {name}"));
        }
    }
    let upstream: BTreeMap<String, Value> =
        sciforge_hub::api::document::from_str(include_str!("reference_inputs/upstream.json"))?;
    if upstream.is_empty() || pins.is_empty() {
        return Err("empty source registry".into());
    }
    for (name, info) in upstream {
        if !info["uri"]
            .as_str()
            .is_some_and(|s| s.starts_with("https://"))
            || !info["sha256"]
                .as_str()
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            faults.push(format!("invalid registry entry: {name}"));
        }
    }
    let text = include_str!("reference_inputs/leap-seconds.list");
    let expires = text
        .lines()
        .find_map(|l| l.strip_prefix("#@"))
        .ok_or("missing leap-table expiry")?
        .trim()
        .parse::<i64>()?;
    let when =
        DateTime::from_timestamp(expires - 2208988800, 0).ok_or("invalid leap-table expiry")?;
    if Utc::now() >= when {
        faults.push(format!("review expired leap-second bulletin ({when})"));
    }
    if !faults.is_empty() {
        return Err(faults.join("\n").into());
    }
    println!(
        "Verified {} local source digests. Leap-second bulletin expires {when}.",
        pins.len()
    );
    Ok(())
}

/// Primary inputs expected for each generated profile. Remote citations distinguish
/// a pinned local transcription from a reference unavailable for offline inspection.
pub fn manifest_sources(profile: &str) -> Result<Value> {
    let (domain, _) = profile.split_once('/').ok_or("invalid profile")?;
    if ![
        "astronomy",
        "biology",
        "chemistry",
        "geology",
        "maths",
        "meteorology",
        "physics",
    ]
    .contains(&domain)
    {
        return Err("unknown domain".into());
    }
    let generator = format!("dataset/src/{domain}.rs");
    let mut inputs = vec![generator.as_str()];
    let cases = "crates/lib/tests/data/dataset_cases/";
    let fixtures: &[&str] = match profile {
        "biology/biomechanics_force_plate" => &["force_plate.json"],
        "biology/biomechanics_kinematics" => &["kinematics.json"],
        "maths/linear_system" => &["matrix.json", "rhs.json", "solution.json", "system.json"],
        "maths/eigenproblem" | "maths/sparse_tensor" => &["matrix.json"],
        "maths/dense_tensor" => &["rhs.json"],
        "meteorology/vertical_sounding" | "meteorology/wind_profile" => &["oun.txt"],
        _ => &[],
    };
    let paths = fixtures
        .iter()
        .map(|file| format!("{cases}{file}"))
        .collect::<Vec<_>>();
    inputs.extend(paths.iter().map(String::as_str));
    match profile {
        "geology/earth_velocity_model" => inputs.push("crates/lib/src/geology/iasp91.tvel"),
        "geology/seismic_waveform" => inputs.push("crates/lib/tests/data/reference-steim2.mseed3"),
        "astronomy/time_corrections" => inputs.push("dataset/references/leap-seconds.list"),
        "astronomy/body_properties" | "astronomy/observatory" => inputs.extend([
            "crates/lib/src/constants/astronomy/astro.rs",
            "dataset/references/epsg-7030.json",
        ]),
        "astronomy/orbital_elements" => inputs.push("dataset/references/jpl-table1.json"),
        "astronomy/ephemeris" => inputs.extend([
            "dataset/references/jpl-table1.json",
            "crates/lib/src/astronomy/ephemeris.rs",
        ]),
        _ => {}
    }
    if profile == "astronomy/body_properties" {
        inputs.extend(["crates/lib/src/astronomy/planetary.rs","crates/lib/src/astronomy/celestial.rs"]);
    }
    let pins: BTreeMap<String, String> =
        sciforge_hub::api::document::from_str(include_str!("contracts/local.json"))?;
    let mut records = Vec::new();
    for uri in inputs {
        let expected = pins
            .get(uri)
            .ok_or_else(|| format!("unregistered source {uri}"))?;
        if hash(&fs::read(source_path(uri)?)?) != *expected {
            return Err(format!("source integrity: {uri}").into());
        }
        records.push(sciforge_hub::api::document::json!({"uri":uri,"revision":format!("sha256:{expected}"),"title":if uri==generator{"SciForge profile generator"}else{"Local scientific source"}}));
    }
    match profile {
        "meteorology/precipitation_accumulation"=>records.push(sciforge_hub::api::document::json!({"uri":crate::public_controls::PITTSFIELD_SOURCE,"title":"Pittsfield MA daily precipitation and monthly total","revision":"CF6PSF FINAL-06-23"})),
        "biology/ecological_observation"=>records.push(sciforge_hub::api::document::json!({"uri":crate::public_controls::PALMER_SOURCE,"title":"Palmer penguins by species and island","revision":"344 survey records, 2007-2009"})),
        "chemistry/spectrum"=>records.push(sciforge_hub::api::document::json!({"uri":crate::public_controls::BK7_SOURCE,"title":"SCHOTT N-BK7 internal transmittance","revision":"Glass code 517642.251, 10 and 25 mm columns"})),
        "physics/circuit_network"=>records.push(sciforge_hub::api::document::json!({"uri":"https://openstax.org/books/physics/pages/19-2-series-circuits","title":"Calculation of equivalent resistance","revision":"Physics section 19.2"})),
        "chemistry/kinetic_rate_law"=>records.push(sciforge_hub::api::document::json!({"uri":"https://openstax.org/books/chemistry-atoms-first/pages/17-4-integrated-rate-laws","title":"Hydrogen peroxide concentration over time","revision":"Figure 17.10 and equation 17.63"})),
        "chemistry/solution_composition"=>records.push(sciforge_hub::api::document::json!({"uri":"https://openstax.org/books/chemistry/pages/3-3-molarity","title":"Sucrose molarity","revision":"Section 3.3, 0.133 mol in 355 mL"})),
        "chemistry/acid_base_dissociation"=>records.push(sciforge_hub::api::document::json!({"uri":"https://oaktrust.library.tamu.edu/server/api/core/bitstreams/01df6b35-18be-4c31-9ee2-1b887cf913b0/content","title":"Aqueous acetic and formic acid dissociation","revision":"Table 3.1, 25 Celsius"})),
        _=>{}
    }
    if matches!(profile,"astronomy/ephemeris"|"astronomy/orbital_elements") {
        records.push(sciforge_hub::api::document::json!({"uri":"https://ssd.jpl.nasa.gov/planets/approx_pos.html","revision":"Table 1, 1800–2050; local transcription identified above","title":"JPL approximate positions"}));
    }
    if profile == "biology/taxonomic_reference" {
        records.push(sciforge_hub::api::document::json!({"uri":"https://www.ncbi.nlm.nih.gov/Taxonomy/Browser/wwwtax.cgi?id=3702","revision":"taxid 3702; consulted 2026-11-27","title":"NCBI Taxonomy: accepted name, species rank and basionym"}));
    }
    for case in crate::public_controls::worked_cases(profile) { records.push(sciforge_hub::api::document::json!({"uri":case.source,"title":case.description,"revision":"Published worked example"})); }
    Ok(Value::Array(records))
}
