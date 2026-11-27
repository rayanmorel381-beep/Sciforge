//! Check declared extents of the current collection independently of the generator.
use crate::Result;
use sciforge_hub::api::document::Value;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Default)]
pub struct Extents(BTreeMap<String, (f64, f64)>);
impl Extents {
    pub fn observe(&mut self, spec: &Value, row: &Value) -> Result<()> {
        for (path, limits) in spec["range"].as_object().ok_or("coverage ranges")? {
            let v = row
                .pointer(path)
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("missing coverage coordinate {path}"))?;
            if let Some(unit) = limits[2].as_str() {
                let parent = path.strip_suffix("/value").ok_or("quantity path")?;
                if row.pointer(parent).ok_or("quantity")?["unit"]["symbol"] != unit {
                    return Err(format!("coverage unit mismatch: {path}").into());
                }
            }
            let entry = self.0.entry(path.clone()).or_insert((v, v));
            entry.0 = entry.0.min(v);
            entry.1 = entry.1.max(v);
        }
        Ok(())
    }
    pub fn finish(
        &self,
        profile: &str,
        spec: &Value,
        count: usize,
        manifest: &Value,
    ) -> Result<()> {
        let resource_names = manifest["resources"]
            .as_array()
            .ok_or("resources")?
            .iter()
            .filter_map(|r| r["path"].as_str())
            .filter(|s| *s != "data.csv")
            .collect::<BTreeSet<_>>();
        let expected = spec["assets"]
            .as_array()
            .ok_or("coverage assets")?
            .iter()
            .filter_map(Value::as_str)
            .collect::<BTreeSet<_>>();
        if spec["records"] != count
            || spec["production"] != manifest["production"]
            || resource_names != expected
        {
            return Err(format!("{profile}: coverage count, production or assets changed").into());
        }
        for (path, (min, max)) in &self.0 {
            for (v, limit) in [min, max]
                .into_iter()
                .zip(spec["range"][path].as_array().ok_or("coverage bounds")?)
            {
                let target = limit.as_f64().ok_or("numeric bound")?;
                if (v - target).abs() > 8. * f64::EPSILON * target.abs().max(f64::MIN_POSITIVE) {
                    return Err(
                        format!("{profile}: {path} extent {v} differs from {target}").into(),
                    );
                }
            }
        }
        Ok(())
    }
}

/// Report differences to other physical systems without applying an equality tolerance.
pub fn public_benchmarks(spec: &Value, rows: &[Value]) -> Result<Value> {
    let mut results = Vec::new();
    if let Some(points) = spec["benchmarks"].as_array() {
        for point in points {
            let path = point["field"].as_str().ok_or("benchmark field")?;
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            for row in rows {
                let mut value = row.pointer(path).and_then(Value::as_f64).ok_or("benchmark value")?;
                if let Some(area_key) = point["per_area"].as_str() {
                    let area = &row[area_key];
                    if area["unit"]["symbol"] != "m2" {
                        return Err("density benchmark requires area in square metres".into());
                    }
                    value /= area["value"].as_f64().filter(|a| *a > 0.0).ok_or("survey area")?;
                }
                if let Some(unit) = point["unit"].as_str() {
                    let quantity = path.strip_suffix("/value").ok_or("benchmark quantity")?;
                    if row.pointer(quantity).ok_or("quantity")?["unit"]["symbol"] != unit {
                        return Err(format!("benchmark unit mismatch for {path}").into());
                    }
                }
                min = min.min(value);
                max = max.max(value);
            }
            let model = match point["selector"].as_str() {
                Some("max") => max,
                Some("min") => min,
                Some("span") => max-min,
                _ => return Err("unknown benchmark statistic".into()),
            };
            let observed = point["public_value"].as_f64().ok_or("public value")?;
            results.push(sciforge_hub::api::document::json!({"label":point["label"],"model":model,"public":observed,"difference":model-observed,"unit":point.get("result_unit").unwrap_or(&point["unit"])}));
        }
    }
    if let Some(samples) = spec["core_samples"].as_array() {
        for sample in samples {
            let interval = &sample["depth_ft"];
            let start = interval[0].as_f64().ok_or("sample top")? * 0.3048;
            let end = interval[1].as_f64().ok_or("sample bottom")? * 0.3048;
            let mut layers = rows.iter().filter(|row| {
                row["top"]["unit"]["symbol"] == "m" && row["bottom"]["unit"]["symbol"] == "m"
                    && row["top"]["value"].as_f64().is_some_and(|z| z <= start)
                    && row["bottom"]["value"].as_f64().is_some_and(|z| z >= end)
            });
            let layer = layers.next().ok_or("core sample outside a single model layer")?;
            if layers.next().is_some() { return Err("ambiguous model layer".into()); }
            results.push(sciforge_hub::api::document::json!({"sample":sample["sample"],"interval_m":[start,end],"model":layer["lithology"],"public":sample["lithology"],"agrees":layer["lithology"]==sample["lithology"]}));
        }
    }
    Ok(Value::Array(results))
}
