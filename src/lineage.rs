//! Bind a serialized field to the experiment that supplied its value, before writing CSV.
use crate::Result;
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue, RunOutput};
use sciforge_hub::api::document::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

pub fn scalar(
    reports: &mut dyn std::io::Write,
    domain: DomainType,
    operation: &str,
    args: &[(&str, f64)],
) -> Result<Value> {
    let name = format!("{domain:?}");
    let value = crate::generate::scalar(reports, domain, operation, args)?;
    let parameters = args
        .iter()
        .map(|(key, value)| ((*key).to_owned(), json!(value)))
        .collect();
    Ok(
        json!({"$sciforge_run":{"domain":name,"operation":operation,"parameters":Value::Object(parameters)},"value":value}),
    )
}

pub struct Recorded {
    binding: Value,
    output: Value,
}
impl Recorded {
    pub fn run(reports: &mut dyn std::io::Write, experiment: &Experiment) -> Result<Self> {
        let result = crate::generate::execute(reports, experiment)?;
        Self::from_result(experiment, &result)
    }

    pub fn from_result(experiment:&Experiment,result:&RunOutput)->Result<Self>{
        let mut parameters = BTreeMap::new();
        for (key, value) in &experiment.parameters {
            let encoded = match value {
                ParameterValue::Scalar(x) => json!(x),
                ParameterValue::Text(x) => json!(x),
                ParameterValue::IntVector(x) => json!({"indices":x}),
                ParameterValue::Matrix(x) => json!({"matrix":x}),
                ParameterValue::Vector(x) => json!({"vector":x}),
                ParameterValue::Sparse {
                    rows,
                    cols,
                    row_ptr,
                    col_idx,
                    values,
                } => {
                    json!({"rows":rows,"cols":cols,"row_ptr":row_ptr,"col_idx":col_idx,"values":values})
                }
                ParameterValue::Polynomial(x) => json!({"polynomial":x}),
                ParameterValue::Integer(x) => json!({"integer":x}),
                _ => return Err("unsupported lineage parameter".into()),
            };
            parameters.insert(key.clone(), encoded);
        }
        let output = sciforge_hub::api::document::from_str(&result.to_json())?;
        Ok(Self {
            binding: json!({"domain":format!("{:?}",experiment.domain),"operation":experiment.function_name,"parameters":Value::Object(parameters),"format":result.format_name()}),
            output,
        })
    }
    pub fn field(&self, pointer: &str) -> Result<Value> {
        let value = self
            .output
            .pointer(pointer)
            .ok_or_else(|| format!("missing runner component {pointer}"))?;
        let mut binding = self.binding.clone();
        binding["component"] = json!(pointer);
        Ok(json!({"$sciforge_run":binding,"value":value}))
    }
    pub fn output(&self) -> &Value {
        &self.output
    }
    pub fn len(&self) -> Option<usize> {
        self.output.as_array().map(Vec::len)
    }
}

pub fn detach(value: &mut Value, path: &str, bindings: &mut BTreeMap<String, Value>) -> Result<()> {
    match value {
        Value::Object(fields) if fields.contains_key("$sciforge_run") => {
            let binding = fields
                .remove("$sciforge_run")
                .ok_or("missing experiment binding")?;
            let actual = fields.remove("value").ok_or("missing bound value")?;
            if !fields.is_empty() {
                return Err("unexpected binding fields".into());
            }
            bindings.insert(path.into(), binding);
            *value = actual;
        }
        Value::Object(fields) => {
            for (k, v) in fields {
                detach(
                    v,
                    &format!("{path}/{}", k.replace('~', "~0").replace('/', "~1")),
                    bindings,
                )?;
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter_mut().enumerate() {
                detach(v, &format!("{path}/{i}"), bindings)?;
            }
        }
        _ => (),
    }
    Ok(())
}

pub fn save(root: &Path, profile: &str, rows: &mut [Value]) -> Result<()> {
    let mut ledger = BTreeMap::new();
    for (i, row) in rows.iter_mut().enumerate() {
        let mut fields = BTreeMap::new();
        detach(row, "", &mut fields)?;
        if !fields.is_empty() {
            ledger.insert(i.to_string(), Value::Object(fields));
        }
    }
    let file = root.join("lineage").join(profile).with_extension("json");
    fs::create_dir_all(file.parent().ok_or("missing lineage directory")?)?;
    fs::write(
        file,
        sciforge_hub::api::document::to_vec(&Value::Object(ledger))?,
    )?;
    Ok(())
}

#[derive(Default)]
pub struct ReplayCache {
    // Only retain the last experiment when several rows project the same series.
    last: Option<(Value, Value)>,
}
pub fn check(
    cache: &mut ReplayCache,
    row: &Value,
    fields: &Value,
    counts: &mut BTreeMap<String, usize>,
) -> Result<()> {
    for (path, binding) in fields.as_object().ok_or("invalid field bindings")? {
        let mut key = None;
        if let Some(pointer) = binding["component"].as_str() {
            let mut identity = binding.as_object().ok_or("invalid binding")?.clone();
            identity.remove("component");
            identity.remove("representation");
            let identity = Value::Object(identity);
            if let Some((previous, output)) = &cache.last
                && previous == &identity
            {
                let expected = output.pointer(pointer).ok_or("missing replay component")?;
                if !matches_field(row.pointer(path), expected, binding)? {
                    return Err(format!("{path}: replay mismatch").into());
                }
                *counts.entry(path.clone()).or_default() += 1;
                continue;
            }
            key = Some(identity);
        }
        let domain = match binding["domain"].as_str() {
            Some("Astronomy") => DomainType::Astronomy,
            Some("Biology") => DomainType::Biology,
            Some("Chemistry") => DomainType::Chemistry,
            Some("Geology") => DomainType::Geology,
            Some("Maths") => DomainType::Maths,
            Some("Meteorology") => DomainType::Meteorology,
            Some("Physics") => DomainType::Physics,
            _ => return Err("unknown experiment domain".into()),
        };
        let operation = binding["operation"].as_str().ok_or("missing operation")?;
        let mut experiment = Experiment::new(domain, operation);
        for (k, v) in binding["parameters"]
            .as_object()
            .ok_or("missing parameters")?
        {
            let parameter = if let Some(x) = v.as_f64() {
                ParameterValue::Scalar(x)
            } else if let Some(x) = v.as_str() {
                ParameterValue::Text(x.into())
            } else if v["rows"].as_u64().is_some() {
                let index = |x: &Value| -> Result<usize> {
                    Ok(usize::try_from(x.as_u64().ok_or("invalid sparse index")?)?)
                };
                let indices = |key: &str| -> Result<Vec<usize>> {
                    v[key]
                        .as_array()
                        .ok_or("missing sparse indices")?
                        .iter()
                        .map(index)
                        .collect()
                };
                ParameterValue::Sparse {
                    rows: index(&v["rows"])?,
                    cols: index(&v["cols"])?,
                    row_ptr: indices("row_ptr")?,
                    col_idx: indices("col_idx")?,
                    values: numbers(&v["values"])?,
                }
            } else if let Some(items) = v["indices"].as_array() {
                ParameterValue::IntVector(
                    items
                        .iter()
                        .map(|x| -> Result<usize> {
                            Ok(usize::try_from(x.as_u64().ok_or("invalid index")?)?)
                        })
                        .collect::<Result<Vec<_>>>()?,
                )
            } else if let Some(rows)=v["matrix"].as_array() {
                ParameterValue::Matrix(rows.iter().map(numbers).collect::<Result<Vec<_>>>()?)
            } else if v["vector"].is_array() {
                ParameterValue::Vector(numbers(&v["vector"])?)
            } else if let Some(coefficients) = v["polynomial"].as_array() {
                ParameterValue::Polynomial(
                    coefficients
                        .iter()
                        .map(|c| c.as_f64().ok_or("invalid coefficient"))
                        .collect::<std::result::Result<Vec<_>, _>>()?,
                )
            } else {
                ParameterValue::Integer(
                    v["integer"]
                        .as_i64()
                        .ok_or("invalid experiment parameter")?,
                )
            };
            experiment = experiment.param(k, parameter);
        }
        let replay = crate::generate::execute(&mut std::io::sink(), &experiment)?;
        if let Some(pointer) = binding["component"].as_str() {
            if binding["format"] != replay.format_name() {
                return Err("runner output format changed".into());
            }
            let output: Value =
                sciforge_hub::api::document::from_str(&replay.to_json())?;
            let expected = output.pointer(pointer).ok_or("missing replay component")?;
            if !matches_field(row.pointer(path), expected, binding)? {
                return Err(format!("{path}: differs from {operation} component {pointer}").into());
            }
            cache.last = key.map(|identity| (identity, output));
            *counts.entry(path.clone()).or_default() += 1;
            continue;
        }
        let RunOutput::Scalar(expected) = replay else {
            return Err(format!("{operation}: expected scalar").into());
        };
        let actual = row
            .pointer(path)
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("missing bound field {path}"))?;
        if !actual.is_finite() || expected.to_bits() != actual.to_bits() {
            return Err(
                format!("{path}: {actual} differs from {operation} RunOutput {expected}").into(),
            );
        }
        *counts.entry(path.clone()).or_default() += 1;
    }
    Ok(())
}

fn numbers(value: &Value) -> Result<Vec<f64>> {
    value
        .as_array()
        .ok_or("expected numeric array")?
        .iter()
        .map(|v| v.as_f64().ok_or_else(|| "expected number".into()))
        .collect()
}

fn represent(value: &Value, representation: &Value) -> Result<Value> {
    match representation["kind"].as_str() {
        Some("number_as_text") => Ok(json!(value.as_f64().ok_or("expected number")?.to_string())),
        Some("presence_from_count") => {
            Ok(json!(
                if value.as_u64().ok_or("expected unsigned count")? > 0 {
                    "present"
                } else {
                    "absent"
                }
            ))
        }
        Some("calendar_day") => {
            let day = value.as_f64().ok_or("expected day")?;
            if day.fract() != 0. || !(1.0..=31.0).contains(&day) {
                return Err("invalid day".into());
            }
            let year = i32::try_from(representation["year"].as_i64().ok_or("expected year")?)?;
            let month = u32::try_from(representation["month"].as_u64().ok_or("expected month")?)?;
            Ok(json!(
                chrono::NaiveDate::from_ymd_opt(year, month, day as u32)
                    .ok_or("invalid calendar date")?
                    .to_string()
            ))
        }
        _ => Err("unknown result representation".into()),
    }
}
fn matches_field(actual: Option<&Value>, expected: &Value, binding: &Value) -> Result<bool> {
    match binding.get("representation") {
        Some(format) => Ok(actual == Some(&represent(expected, format)?)),
        None => Ok(actual == Some(expected)),
    }
}
pub fn formatted(mut tagged: Value, format: Value) -> Result<Value> {
    let value = represent(&tagged["value"], &format)?;
    tagged["$sciforge_run"]["component"] = tagged["$sciforge_run"]
        .get("component")
        .cloned()
        .unwrap_or(json!(""));
    if tagged["$sciforge_run"].get("format").is_none() {
        tagged["$sciforge_run"]["format"] = json!("Scalar");
    }
    tagged["$sciforge_run"]["representation"] = format;
    tagged["value"] = value;
    Ok(tagged)
}

/// Count numeric leaves whose value was not supplied by a replayed output.
/// This also includes numeric inputs, constants and transcribed observations.
pub fn inventory_unbound(
    value: &Value,
    bindings: &Value,
    path: &str,
    group: &str,
    counts: &mut BTreeMap<String, usize>,
) {
    if bindings.get(path).is_some() {
        return;
    }
    match value {
        Value::Object(fields) => {
            for (key, v) in fields {
                let token = key.replace('~', "~0").replace('/', "~1");
                inventory_unbound(
                    v,
                    bindings,
                    &format!("{path}/{token}"),
                    &format!("{group}/{token}"),
                    counts,
                );
            }
        }
        Value::Array(items) => {
            for (index, v) in items.iter().enumerate() {
                inventory_unbound(
                    v,
                    bindings,
                    &format!("{path}/{index}"),
                    &format!("{group}/*"),
                    counts,
                );
            }
        }
        Value::Number(_) => *counts.entry(group.to_owned()).or_default() += 1,
        _ => {}
    }
}
