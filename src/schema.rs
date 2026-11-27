use crate::Result;
use sciforge_hub::api::document::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

pub struct Schemas {
    root: PathBuf,
    compiled: HashMap<String, sciforge_hub::api::schema::Validator>,
}
impl Schemas {
    pub fn new() -> Result<Self> {
        Ok(Self {
            root: Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("schemas")
                .canonicalize()?,
            compiled: HashMap::new(),
        })
    }
    fn document(
        &self,
        path: &Path,
        fragment: &str,
        active: &mut HashSet<(PathBuf, String)>,
    ) -> Result<Value> {
        let path = path.canonicalize()?;
        let target = (path.clone(), fragment.to_owned());
        if !path.starts_with(&self.root) || !active.insert(target.clone()) {
            return Err("schema reference escapes root or cycles".into());
        }
        let doc: Value = sciforge_hub::api::document::from_slice(&fs::read(&path)?)?;
        let mut value = if fragment.is_empty() {
            doc
        } else {
            doc.pointer(fragment)
                .ok_or_else(|| format!("unknown schema pointer {fragment} in {}", path.display()))?
                .clone()
        };
        self.expand(&mut value, &path, active)?;
        active.remove(&target);
        Ok(value)
    }
    fn expand(
        &self,
        v: &mut Value,
        base: &Path,
        active: &mut HashSet<(PathBuf, String)>,
    ) -> Result<()> {
        match v {
            Value::Object(o) if o.contains_key("$ref") => {
                let reference = o["$ref"].as_str().ok_or("invalid schema reference")?;
                let (file, fragment) = reference.split_once('#').unwrap_or((reference, ""));
                if o.len() != 1
                    || file.contains(':')
                    || (!fragment.is_empty() && !fragment.starts_with('/'))
                {
                    return Err("unsupported schema reference".into());
                }
                let path = if file.is_empty() {
                    base.to_owned()
                } else {
                    base.parent().ok_or("missing schema directory")?.join(file)
                };
                *v = self.document(&path, fragment, active)?;
            }
            Value::Object(o) => {
                for child in o.values_mut() {
                    self.expand(child, base, active)?
                }
            }
            Value::Array(a) => {
                for child in a {
                    self.expand(child, base, active)?
                }
            }
            _ => {}
        };
        Ok(())
    }
    pub fn validator(&mut self, name: &str) -> Result<&sciforge_hub::api::schema::Validator> {
        if !self.compiled.contains_key(name) {
            let v = self.document(
                &self.root.join(format!("{name}.schema.json")),
                "",
                &mut HashSet::new(),
            )?;
            self.compiled.insert(
                name.to_string(),
                sciforge_hub::api::schema::validator_for(&v).map_err(|e| e.to_string())?,
            );
        }
        Ok(&self.compiled[name])
    }
}

pub fn profiles() -> Result<std::collections::BTreeSet<String>> {
    use std::collections::BTreeSet;
    let schema_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
    let mut expected = BTreeSet::new();
    for domain in fs::read_dir(schema_root)? {
        let dom = domain?.path();
        if dom.is_dir() {
            for doc in fs::read_dir(&dom)? {
                let doc = doc?.path();
                if let Some(profile) = doc
                    .file_name()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.strip_suffix(".schema.json"))
                {
                    expected.insert(format!(
                        "{}/{profile}",
                        dom.file_name()
                            .ok_or("domain")?
                            .to_str()
                            .ok_or("domain UTF-8")?
                    ));
                }
            }
        }
    }
    Ok(expected)
}

#[cfg(test)]
mod output_tests {
    use super::*;
    use sciforge_hub::prelude::RunOutput;
    use sciforge_hub::api::document::{from_str, json};

    #[test]
    fn profiles_use_native_output_fields() -> Result<()> {
        let mut schemas = Schemas::new()?;
        let tensor = RunOutput::TensorOut {
            shape: vec![2],
            data: vec![1., 2.],
        };
        let validator = schemas.validator("run_tensor")?;
        validator
            .validate(&from_str(&tensor.to_json())?)
            .map_err(|e| e.to_string())?;
        assert!(
            validator
                .validate(&json!({"values":[1.,2.],"shape":[2]}))
                .is_err()
        );
        let series = RunOutput::TimeSeries {
            times: vec![0., 1.],
            values: vec![2., 4.],
        };
        let validator = schemas.validator("run_time_series")?;
        validator
            .validate(&from_str(&series.to_json())?)
            .map_err(|e| e.to_string())?;
        assert!(
            validator
                .validate(&json!({"times":[0.,1.],"x":[2.,4.]}))
                .is_err()
        );
        Ok(())
    }
}
