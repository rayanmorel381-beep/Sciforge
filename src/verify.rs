use crate::{Result, generate::hash, schema::Schemas};
use sciforge_hub::api::document::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
fn read(p: &Path) -> Result<Value> {
    Ok(sciforge_hub::api::document::from_reader(fs::File::open(p)?)?)
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().ok_or_else(|| format!("missing {k}").into())
}
fn local(root: &Path, name: &str) -> Result<PathBuf> {
    let path = root.join(name).canonicalize()?;
    if !path.starts_with(root.canonicalize()?) {
        return Err("resource outside candidate".into());
    }
    Ok(path)
}
fn read_bindings(path: &Path, profile: &str, resource: &str, spec: &Value) -> Result<Value> {
    let expected = spec["run_binding_sha256"][resource].as_str()
        .ok_or_else(|| format!("{profile}/{resource}: unexpected binding ledger"))?;
    let bytes = fs::read(path)?;
    let actual = hash(&bytes);
    if actual != expected {
        return Err(format!("{profile}/{resource}: row, field, operation or input differs from the recorded RunOutput bindings (expected {expected}, actual {actual})").into());
    }
    Ok(sciforge_hub::api::document::from_slice(&bytes)?)
}
pub fn check(root: &Path, complete: bool) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    let mut schemas = Schemas::new()?;
    let catalogue = read(&root.join("catalogue.json"))?;
    schemas
        .validator("catalogue")?
        .validate(&catalogue)
        .map_err(|e| e.to_string())?;
    let contract: Value = sciforge_hub::api::document::from_str(include_str!("../references/coverage.json"))?;
    let mut review = vec![];
    let published = crate::public_records::collections()?;
    let mut seen_public = std::collections::BTreeSet::new();
    let mut faults = Vec::new();
    for entry in catalogue["datasets"].as_array().ok_or("catalogue")? {
        let mut control_sources=Value::Null;
        crate::diagnostic::begin();
        let result = (|| -> Result<()> {
        let file = local(root, field(entry, "file")?)?;
        let dir = file.parent().ok_or("missing directory")?;
        let bytes = fs::read(&file)?;
        if entry["sha256"] != hash(&bytes) || entry["size"] != bytes.len() {
            return Err("catalogue integrity mismatch".into());
        }
        let manifest = read(&dir.join("manifest.json"))?;
        schemas
            .validator("manifest")?
            .validate(&manifest)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        if manifest["id"] != entry["id"] || manifest["version"] != entry["version"] {
            return Err("catalogue and manifest disagree".into());
        }
        control_sources=manifest["sources"].clone();
        let resources = manifest["resources"].as_array().ok_or("resources")?;
        for r in resources {
            let bytes = fs::read(local(dir, field(r, "path")?)?)?;
            if r["integrity"]["sha256"] != hash(&bytes) || r["integrity"]["size"] != bytes.len() {
                return Err("manifest integrity mismatch".into());
            }
        }
        let res = resources
            .iter()
            .find(|r| r["path"].as_str() == file.file_name().and_then(|s| s.to_str()))
            .ok_or("missing catalogue resource")?;
        let profile = res["profiles"][0].as_str().ok_or("profile required")?;
        let validator = schemas.validator(profile)?;
        let def = read(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("schemas/{profile}.schema.json")),
        )?;
        let mut csv = crate::records::Records::new(&bytes)?;
        let headers = csv.header.clone();
        let mut count = 0;
        let mut controls = 0;
        let is_local_model = entry["file"].as_str() == Some(&format!("{profile}/data.csv"));
        let public_case = published.iter().find(|c| entry["file"] == c.file() && c.profile == profile);
        if let Some(case)=public_case {
            if !seen_public.insert(case.file()) { return Err("duplicate public collection".into()); }
        }
        if complete && public_case.is_none() && (!is_local_model || !seen.insert(profile.to_owned())) {
            return Err("unexpected or duplicate generated profile".into());
        }
        if is_local_model && manifest["sources"] != crate::sources::manifest_sources(profile)? {
            return Err(format!("{profile}: source or revision mismatch").into());
        }
        let spec = &contract[profile];
        let mut ledger = if is_local_model && complete {
            read_bindings(&local(root,&format!("lineage/{profile}.json"))?, profile, "data.csv", spec)?.as_object().ok_or("invalid lineage ledger")?.clone()
        } else { Default::default() };
        let mut unbound=std::collections::BTreeMap::new();
        let mut cache=crate::lineage::ReplayCache::default();
        let mut replayed_fields = std::collections::BTreeMap::new();
        if is_local_model && complete {
            for resource in resources {
                let name = field(resource, "path")?;
                let ledger = root.join("asset-lineage").join(profile).join(name);
                if !name.ends_with(".json") { continue; }
                let asset=read(&local(dir,name)?)?;
                let bindings = if ledger.try_exists()? {
                    read_bindings(&ledger, profile, name, spec)?
                } else if spec["run_binding_sha256"].get(name).is_some() {
                    return Err(format!("{profile}/{name}: missing RunOutput bindings").into());
                } else { Value::Null };
                crate::lineage::inventory_unbound(&asset,&bindings,"",&format!("{name}#"),&mut unbound);
                let mut counts = std::collections::BTreeMap::new();
                if bindings != Value::Null {crate::lineage::check(&mut cache,&asset, &bindings, &mut counts)?;}
                if let Some(expected) = spec["required_asset_replays"].get(name) {
                    if expected.as_u64() != Some(counts.values().sum::<usize>() as u64) {
                        return Err(format!("{profile}: incomplete replay coverage in {name}").into());
                    }
                }
                for (path,count) in counts {
                        replayed_fields.insert(format!("{name}#{path}"),count);
                }
            }
        }
        let mut extents = crate::coverage::Extents::default();
        let public = &spec["public_comparison"];
        let has_benchmark = public["benchmarks"].is_array() || public["core_samples"].is_array();
        let mut reference_rows = Vec::new();
        let mut numeric_checks = 0usize;
        let mut numeric_reference = None;
        while let Some(record) = csv.next()? {
            crate::diagnostic::row(Some(count+1));
            let mut row = json!({});
            for (key, value) in headers.iter().zip(record.iter()) {
                if !value.is_empty() {
                    row[key] = if def["properties"][key]["type"] == "string"
                        || def["properties"][key]["enum"]
                            .as_array()
                            .is_some_and(|a| a.iter().all(Value::is_string))
                    {
                        json!(value)
                    } else {
                        sciforge_hub::api::document::from_str(value)?
                    };
                    if key.ends_with("_resource") {
                        local(dir, value)?;
                    }
                }
            }
            validator
                .validate(&row)
                .map_err(|e| format!("{profile} row {}: {e}", count + 1))?;
            let bindings=ledger.remove(&count.to_string()).unwrap_or(Value::Null);
            if is_local_model && complete {crate::lineage::inventory_unbound(&row,&bindings,"","",&mut unbound);}
            if bindings != Value::Null {
                crate::lineage::check(&mut cache,&row,&bindings,&mut replayed_fields)
                    .map_err(|e|format!("{profile} row {}: {e}",count+1))?;
            }
            let close = |v: &Value, x: f64, t: f64, field:&str| v.as_f64().is_some_and(|y|
                crate::diagnostic::named(field,y,x,t).is_ok());
            if is_local_model && let Some(source) = crate::reference::numeric(profile, &row)? {
                numeric_checks += 1;
                numeric_reference = Some(source);
            }
            if is_local_model {
                extents.observe(spec, &row)?;
            }
            let expected = match profile {
                "astronomy/ephemeris"
                    if is_local_model && row["body"] == "Earth-Moon barycenter"
                        && row["instant"]["epoch"] == "2451545" =>
                {
                    Some(
                        close(&row["position"]["components"][0], -0.1772, 0.0002,"position.x")
                            && close(&row["position"]["components"][1], 0.9672, 0.0002,"position.y"),
                    )
                }
                "geology/earth_velocity_model" if is_local_model && row["depth_km"] == 20. => {
                    let above = row["interface_side"] == "above";
                    Some(
                        close(&row["vp_km_s"], if above { 5.8 } else { 6.5 }, 1e-12,"vp")
                            && close(&row["vs_km_s"], if above { 3.36 } else { 3.75 }, 1e-12,"vs"),
                    )
                }
                "meteorology/vertical_sounding" if is_local_model && row["pressure_pa"] == 96600. => Some(
                    close(&row["height_m"], 345., 0.,"height")
                        && close(&row["temperature_k"], 295.35, 1e-10,"temperature"),
                ),
                _ => None,
            };
            if let Some(ok) = expected {
                if !ok {
                    return Err(format!("{profile}: documented control mismatch").into());
                }
                controls += 1;
            }
            count += 1;
            if public_case.is_some() || is_local_model
                && (has_benchmark || matches!(
                    profile,
                    "physics/circuit_network" | "astronomy/ephemeris" | "astronomy/filter_response" | "chemistry/spectrum"
                        | "biology/taxonomic_reference"
                        | "biology/ecological_interactions"
                        | "chemistry/species"
                        | "astronomy/body_properties"
                        | "astronomy/time_corrections"
                        | "maths/interpolation_problem"
                        | "maths/statistical_sample"
                        | "meteorology/weather_analysis_grid"
                        | "meteorology/forecast_grid"
                        | "meteorology/ensemble_forecast"
                        | "physics/acoustic_measurement"
                        | "physics/material_property"
                        | "geology/radiometric_measurement"
                        | "physics/fluid_flow_field"
                        | "maths/probability_distribution"
                        | "biology/biostatistical_cohort_summary"
                        | "biology/ecological_observation"
                        | "meteorology/climate_normal"
                        | "maths/pde_boundary_value"
                        | "chemistry/reaction_stoichiometry"
                        | "maths/ode_initial_value"
                        | "maths/optimization_problem"
                        | "chemistry/crystal_structure"
                        | "maths/weighted_graph"
                        | "chemistry/kinetic_rate_law"
                        | "maths/dense_tensor"
                        | "maths/sparse_tensor"
                        | "maths/eigenproblem"
                        | "geology/seismic_waveform"
                        | "geology/earth_velocity_model"
                        | "meteorology/vertical_sounding"
                        | "meteorology/wind_profile"
                        | "chemistry/heat_capacity_curve"
                        | "chemistry/thermochemical_property"
                        | "maths/linear_system"
                        | "biology/biomechanics_force_plate"
                        | "biology/biomechanics_kinematics"
                ))
            {
                reference_rows.push(row);
            }
        }
        crate::diagnostic::row(None);
        if complete && is_local_model && let Some(required)=spec["required_field_replays"].as_object() {
            for (path,expected) in required {
                if expected.as_u64()!=replayed_fields.get(path).map(|n|*n as u64) {
                    return Err(format!("{profile}: incomplete replay coverage for {path}").into());
                }
            }
        }
        if is_local_model && complete {
            let limits = spec["unbound_numeric_limits"].as_object()
                .ok_or_else(|| format!("{profile}: missing numeric coverage contract"))?;
            let mut classified = std::collections::BTreeSet::new();
            if let Some(origins) = spec["unbound_numeric_origins"].as_object() {
                for (origin, paths) in origins {
                    for path in paths.as_array().ok_or("invalid origin path list")? {
                        let path = path.as_str().ok_or("invalid origin path")?;
                        if origin.is_empty() || !limits.contains_key(path) || !classified.insert(path) {
                            return Err(format!("{profile}: inconsistent origin for {path}").into());
                        }
                    }
                }
            }
            if let Some(path) = limits.keys().find(|p| !classified.contains(p.as_str())) {
                return Err(format!("{profile}: missing origin for {path}").into());
            }
            for (path, observed) in &unbound {
                let maximum = limits.get(path).and_then(Value::as_u64).unwrap_or(0);
                if *observed as u64 > maximum {
                    return Err(format!("{profile}: {path} has {observed} numeric values without RunOutput provenance, permitted {maximum}").into());
                }
            }
        }
        if !ledger.is_empty() {return Err("lineage points outside the dataset".into());}
        let required = match profile {
            "astronomy/ephemeris" | "meteorology/vertical_sounding" => 1,
            "geology/earth_velocity_model" => 2,
            _ => 0,
        };
        if count == 0 || (is_local_model && controls < required) {
            return Err(format!("{profile}: missing required records or controls").into());
        }
        if is_local_model {
            extents.finish(profile, spec, count, &manifest)?;
        }
        if let Some(case) = public_case {
            let (evidence,observation) = case.verify(&manifest,dir,&reference_rows)?;
            for item in &evidence {
                schemas.validator("source_discrepancy")?.validate(item).map_err(|e| e.to_string())?;
            }
            let status = if !evidence.is_empty() {"source discrepancy demonstrated"}
                else if observation.is_some() {"public inputs replayed; see derived quantities"}
                else {"published records checked; see scope"};
            let scope = observation.as_ref().and_then(|v|v["scope"].as_str()).unwrap_or(case.scope());
            review.push(json!({"profile":profile,"collection":case.file(),"records":count,"source":case.sources[0],"reference_status":status,"demonstrations":evidence,"observation_replay":observation,"scope":scope}));
            return Ok(());
        }
        let comparisons = if is_local_model {
            crate::reference::check(profile, &reference_rows, dir)?
        } else {
            json!([])
        };
        let external = if is_local_model && has_benchmark { crate::coverage::public_benchmarks(public, &reference_rows)? } else { Value::Null };
        review.push(json!({"profile":profile,"field_replays":replayed_fields,"numeric_fields_without_run_binding_including_inputs":unbound,"generator_source":format!("dataset/src/{}.rs",profile.split('/').next().unwrap_or("")),"contextual_benchmarks":external,"coverage":if is_local_model{spec.clone()}else{Value::Null},"numeric_reference":numeric_reference,"numeric_rows_checked":numeric_checks,"comparisons":comparisons,"reference_status":if controls>0 || numeric_checks>0 || comparisons.as_array().is_some_and(|a|!a.is_empty()){"checked (see scope)"}else{"no independent reference compared"},"records":count,"documented_control_rows":controls,"reference":match profile{"astronomy/ephemeris"=>Some("crates/lib/tests/domain_workflows.rs"),"geology/earth_velocity_model"|"meteorology/vertical_sounding"=>Some("crates/lib/tests/data/dataset_cases/README.md"),_=>None}}));
        let status = review.last().and_then(|entry| entry["reference_status"].as_str()).ok_or("missing audit status")?;
        sciforge_hub::tools::validation::log_profile(std::io::stderr().lock(), profile, count, status)?;

        Ok(())
        })();
        let file=entry["file"].as_str().unwrap_or("(unknown)");
        let error=result.err().map(|e|e.to_string());
        for mut finding in crate::diagnostic::finish(file,error.as_deref()) {
            finding["collection_sources"]=control_sources.clone();
            faults.push(finding);
        }
    }
    if !faults.is_empty() { return Err(crate::diagnostic::Failures(faults).into()); }
    if complete {
        if seen_public.len()!=published.len() {return Err("coverage mismatch: missing public collection".into());}
        let expected = crate::schema::profiles()?;
        if expected != seen {
            return Err(format!(
                "profile coverage mismatch: missing {:?}, unexpected {:?}",
                expected.difference(&seen),
                seen.difference(&expected)
            )
            .into());
        }
    }
    fs::write(
        root.join("review.json"),
        sciforge_hub::api::document::to_vec_pretty(&review)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_public_catalogue_is_not_a_complete_candidate() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join("catalogue.json"),
            br#"{"schema_version":1,"datasets":[]}"#,
        )
        .unwrap();
        assert!(
            check(temp.path(), true)
                .unwrap_err()
                .to_string()
                .contains("coverage")
        );
    }
    #[test]
    fn corrected_work_sign_is_enforced() {
        let row = json!({"state_variables":{"volume":{"value":0.02}},"work":{"value":-1728.94},"heat":{"value":-1728.94}});
        assert!(crate::reference::numeric("physics/thermodynamic_path", &row).is_err());
    }
}
