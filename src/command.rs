use crate::{Result, generate, schema::Schemas, verify};
use std::{fs, path::Path};
pub fn run(args: &[std::ffi::OsString]) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    match args {
        [] => update(root),
        [cmd] if cmd == "update" => update(root),
        [cmd] if cmd == "audit" => {
            crate::sources::check_published_references(root)?;
            crate::sources::check()?;
            audit()
        }
        [cmd] if cmd == "check-sources" => {
            crate::sources::check_published_references(root)?;
            crate::sources::check()?;
            verify::check(&root.join("generated"), true).map(|_| ())
        }
        [cmd, path] if cmd == "check" => verify::check(Path::new(path), true).map(|_| ()),
        [cmd, path] if cmd == "generate" => {
            crate::sources::check()?;
            stage(Path::new(path), None)
        }
        [cmd, path, inputs] if cmd == "import-local" => {
            stage(Path::new(path), Some(Path::new(inputs)))
        }
        [cmd, baseline] if cmd == "monitor-sources" => crate::headers::monitor(Path::new(baseline)),
        [cmd, dir, baseline] if cmd == "compare-headers" => {
            crate::headers::compare(Path::new(dir), Path::new(baseline))
        }
        _ => Err("unknown dataset command or arguments".into()),
    }
}
fn stage(path: &Path, sources: Option<&Path>) -> Result<()> {
    if path.exists() {
        return Err("destination exists".into());
    }
    let tmp = tempfile::tempdir_in(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    match sources {
        Some(dir) => crate::import::import(&mut Schemas::new()?, dir, tmp.path())?,
        None => generate::all(tmp.path())?,
    }
    let review = verify::check(tmp.path(), sources.is_none())?;
    let report_dir = tmp.path().join("reports");
    fs::create_dir(&report_dir)?;
    fs::write(report_dir.join("review.json"), sciforge_hub::api::document::to_vec_pretty(&review)?)?;
    fs::rename(tmp.path(), path)?;
    println!("Candidate: {}", path.display());
    Ok(())
}

fn inventory(root: &Path) -> Result<std::collections::BTreeMap<std::path::PathBuf, String>> {
    let mut files = std::collections::BTreeMap::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(dir) = directories.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                directories.push(path)
            } else if kind.is_file() {
                files.insert(
                    path.strip_prefix(root)?.to_owned(),
                    generate::hash(&fs::read(path)?),
                );
            } else {
                return Err(format!("unsupported dataset entry {}", path.display()).into());
            }
        }
    }
    Ok(files)
}

fn missing_public_series(review: &[sciforge_hub::api::document::Value]) -> std::collections::BTreeMap<String, sciforge_hub::api::document::Value> {
    use sciforge_hub::api::document::json;
    let mut missing = std::collections::BTreeMap::new();
    for row in review {
        let comparison = &row["coverage"]["public_comparison"];
        if comparison["status"] != "no matching independent public series verified offline" {
            continue;
        }
        let Some(profile) = row["profile"].as_str() else {continue;};
        let public_cases: Vec<_> = review.iter()
            .filter(|case| case["profile"] == profile && case["collection"].is_string())
            .map(|case| json!({"collection":case["collection"],"source":case["source"],"scope":case["scope"]}))
            .collect();
        missing.insert(profile.to_owned(), json!({
            "primary_series_gap":comparison["reason"],
            "worked_case_resource":comparison["worked_case_resource"],
            "separately_verified_public_cases":public_cases
        }));
    }
    missing
}

fn audit() -> Result<()> {
    let published = Path::new(env!("CARGO_MANIFEST_DIR")).join("generated");
    let expected = inventory(&published)?;
    let expected_review = fs::read(published.with_file_name("reports").join("review.json"))?;
    for pass in 1..=2 {
        let tmp = tempfile::tempdir()?;
        generate::all(tmp.path())?;
        let review = verify::check(tmp.path(), true)?;
        if sciforge_hub::api::document::to_vec_pretty(&review)? != expected_review {
            return Err(format!("replay {pass} differs from reports/review.json").into());
        }
        let actual = inventory(tmp.path())?;
        if let Some(path) = expected
            .keys()
            .chain(actual.keys())
            .find(|p| expected.get(*p) != actual.get(*p))
        {
            return Err(format!(
                "replay {pass} differs from dataset/generated at {}",
                path.display()
            )
            .into());
        }
    }
    let review: Vec<sciforge_hub::api::document::Value> =
        sciforge_hub::api::document::from_slice(&expected_review)?;
    let pending = review
        .iter()
        .filter(|r| r["reference_status"] == "no independent reference compared")
        .count();
    let missing = missing_public_series(&review).len();
    let outside_tolerance = review.iter()
        .filter_map(|row| row["comparisons"].as_array())
        .flatten()
        .filter(|comparison| comparison["status"].as_str().is_some_and(|s| s.starts_with("outside tolerance")))
        .count();
    let discrepancies = review
        .iter()
        .filter_map(|r| r["demonstrations"].as_array())
        .map(Vec::len)
        .sum::<usize>();
    println!(
        "{} collections replayed twice; {pending} without a scoped control; {missing} primary profiles explicitly lack a comparable public series; {outside_tolerance} retained comparisons outside tolerance; {discrepancies} documented source discrepancies (see review.json).",
        review.len()
    );
    Ok(())
}

/// Build and validate beside the live collection. A failed run retains the previous collection.
fn update(root: &Path) -> Result<()> {
    use sciforge_hub::api::document::{json, to_vec_pretty};
    use std::io::Write;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join(".update.lock"))?;
    lock.lock()?;
    fs::create_dir_all(root.join("reports"))?;
    recover_collection(root)?;
    let result = build_update(root);
    let report = match &result {
        Ok((changes,missing,diagnoses)) => {
            let status = if missing.is_empty() && !diagnoses.is_empty() {
                "generated_with_documented_differences"
            } else if missing.is_empty() {
                "generated_and_checked"
            } else {
                "generated_with_public_comparison_gaps"
            };
            json!({"status":status,"retained_differences":diagnoses,"missing_comparable_public_series":missing,"changes":changes,"profile_report":"reports/review.json","benchmark_report":"reports/benchmark-report.jsonl"})
        }
        Err(e) => {
            let findings=e.downcast_ref::<crate::diagnostic::Failures>().map(|report| &report.0);
            json!({"status":"failed","diagnostics":findings,"error":e.to_string(),"previous_collection_retained":true})
        }
    };
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    file.write_all(&to_vec_pretty(&report)?)?;
    file.persist(root.join("reports/update-report.json"))?;
    result.map(|_| ())
}

fn build_update(root: &Path) -> Result<(Vec<String>,std::collections::BTreeMap<String,sciforge_hub::api::document::Value>,Vec<sciforge_hub::api::document::Value>)> {
    crate::sources::check()?;
    crate::sources::publish_references(root)?;
    let live = root.join("generated");
    let temp = tempfile::Builder::new().prefix(".dataset-stage-").tempdir_in(root)?;
    fs::write(temp.path().join("owner"), b"sciforge-dataset:update")?;
    let candidate = temp.path().join("candidate");
    fs::create_dir(&candidate)?;
    let mut reports = tempfile::NamedTempFile::new_in(root)?;
    {
        use std::io::Write;
        let mut writer = std::io::BufWriter::new(reports.as_file_mut());
        generate::all_with_reports(&candidate, &mut writer)?;
        writer.flush()?;
    }
    {
        use std::io::{BufRead, BufReader};
        let mut schemas = Schemas::new()?;
        let validator = schemas.validator("benchmark_report")?;
        let native = sciforge_hub::prelude::RunOutput::JSON_SCHEMA;
        if fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas/run_output.schema.json"))?
            != native.as_bytes()
        {
            return Err("dataset RunOutput schema differs from sciforge-hub".into());
        }
        let contract: sciforge_hub::api::document::Value =
            sciforge_hub::api::document::from_str(native)?;
        let mut formats = std::collections::BTreeMap::new();
        for (name, spec) in contract["$defs"]
            .as_object()
            .ok_or("missing RunOutput definitions")?
        {
            formats.insert(
                name.as_str(),
                sciforge_hub::api::schema::validator_for(spec).map_err(|e| e.to_string())?,
            );
        }
        for (index, line) in BufReader::new(fs::File::open(reports.path())?)
            .lines()
            .enumerate()
        {
            let record: sciforge_hub::api::document::Value =
                sciforge_hub::api::document::from_slice(line?.as_bytes())?;
            validator
                .validate(&record)
                .map_err(|error| format!("benchmark report line {}: {error}", index + 1))?;
            let name = record["result_format"]
                .as_str()
                .ok_or("benchmark result format missing")?;
            let decoded: sciforge_hub::api::document::Value =
                sciforge_hub::api::document::from_str(
                    record["result"]
                        .as_str()
                        .ok_or("missing serialized result")?,
                )?;
            formats
                .get(name)
                .ok_or("unknown RunOutput format")?
                .validate(&decoded)
                .map_err(|error| {
                    format!("benchmark report line {} ({name}): {error}", index + 1)
                })?;
        }
    }
    let review = verify::check(&candidate, true)?;
    let mut review_file = tempfile::NamedTempFile::new_in(root.join("reports"))?;
    std::io::Write::write_all(&mut review_file, &sciforge_hub::api::document::to_vec_pretty(&review)?)?;
    let missing = missing_public_series(&review);
    let mut diagnoses=Vec::new();
    for entry in &review {
        for item in entry["comparisons"].as_array().into_iter().flatten() {
            if item["status"].as_str().is_some_and(|s| s.starts_with("outside tolerance")) {
                diagnoses.push(sciforge_hub::api::document::json!({"profile":entry["profile"],"comparison":item}));
            }
        }
    }
    let after = inventory(&candidate)?;
    let before = if live.try_exists()? {
        inventory(&live)?
    } else {
        Default::default()
    };
    let changes = before
        .keys()
        .chain(after.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter(|path| before.get(*path) != after.get(*path))
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    if !live.try_exists()? {
        fs::rename(candidate, live)?;
    } else if !changes.is_empty() {
        replace_collection(&candidate, &live)?;
    }
    review_file.persist(root.join("reports/review.json"))?;
    reports.persist(root.join("reports/benchmark-report.jsonl"))?;
    Ok((changes,missing,diagnoses))
}

// Some mounted media do not implement directory exchange. Keep a recoverable
// previous collection across the two renames and clean it after installation.
fn recover_collection(root: &Path) -> Result<()> {
    let live = root.join("generated");
    // The update lock is held. Recover a previous tree left in its staging area.
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_name().to_string_lossy().starts_with(".dataset-stage-")
            || !entry.file_type()?.is_dir() {
            continue;
        }
        if fs::read(entry.path().join("owner")).ok().as_deref() != Some(b"sciforge-dataset:update") {
            continue;
        }
        let backup = entry.path().join("previous");
        if backup.is_dir() && !live.try_exists()? {
            fs::rename(backup, &live)?;
        }
        fs::remove_dir_all(entry.path())?;
    }
    Ok(())
}

fn replace_collection(candidate: &Path, live: &Path) -> Result<()> {
    let backup = candidate.with_file_name("previous");
    fs::rename(live, &backup)?;
    if let Err(e) = fs::rename(candidate, live) {
        fs::rename(&backup, live)?;
        return Err(e.into());
    }
    fs::remove_dir_all(&backup)?;
    Ok(())
}

#[cfg(test)]
mod update_tests {
    use super::*;

    #[test]
    fn create_update_and_repeat() -> Result<()> {
        let temp = tempfile::tempdir()?;
        update(temp.path())?;
        let file = temp
            .path()
            .join("generated/geology/seismic_station/data.csv");
        let expected = fs::read(&file)?;
        fs::write(&file, b"stale")?;
        update(temp.path())?;
        assert_eq!(fs::read(&file)?, expected);
        let report = fs::read_to_string(temp.path().join("reports/update-report.json"))?;
        assert!(report.contains("geology/seismic_station/data.csv"));
        update(temp.path())?;
        let report = fs::read_to_string(temp.path().join("reports/update-report.json"))?;
        assert!(report.contains("\"changes\": []"));
        Ok(())
    }

    #[test]
    fn recovers_interrupted_directory_replacement() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let old = temp.path().join(".dataset-stage-test/previous");
        fs::create_dir_all(&old)?;
        fs::write(old.with_file_name("owner"), b"sciforge-dataset:update")?;
        fs::write(old.join("marker"), b"previous")?;
        recover_collection(temp.path())?;
        assert_eq!(fs::read(temp.path().join("generated/marker"))?, b"previous");
        Ok(())
    }
}
