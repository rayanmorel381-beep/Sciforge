//! Read the versioned SciForge dataset and validate it against its published schemas.
use sciforge_lib::dataset::{read_resource, sha256_hex};
use sciforge_parser::json::document::Value;
use std::collections::{HashMap, HashSet};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Repository {
    revision: String,
    schemas: HashMap<String, Value>,
    legacy_layout: bool,
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

impl Repository {
    /// Pin the datasets branch once, so the catalogue, its schemas and CSVs share a single commit.
    pub fn main_branch() -> Result<Self> {
        let bytes = read_resource(
            "https://api.github.com/repos/rayanmorel381-beep/Sciforge/commits/datasets",
            u64::MAX,
        )?
        .ok_or("missing datasets revision")?;
        let meta: Value = sciforge_parser::json::document::from_slice(&bytes)?;
        Self::at_revision(meta["sha"].as_str().ok_or("missing datasets revision")?)
    }
    pub fn at_revision(revision: &str) -> Result<Self> {
        if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected full Git commit SHA".into());
        }
        Ok(Self {
            revision: revision.to_owned(),
            schemas: HashMap::new(),
            legacy_layout: false,
        })
    }
    pub fn revision(&self) -> &str {
        &self.revision
    }
    fn url(&self, path: &str) -> String {
        format!(
            "https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/{}/{path}",
            self.revision
        )
    }
    /// Return a published schema with all of its relative references resolved.
    pub fn schema(&mut self, name: &str) -> Result<Value> {
        self.resolve(name, &mut HashSet::new())
    }
    fn resolve(&mut self, name: &str, active: &mut HashSet<String>) -> Result<Value> {
        let (document, fragment) = name.split_once('#').unwrap_or((name, ""));
        if !document.split('/').all(identifier)
            || (!fragment.is_empty() && !fragment.starts_with('/'))
        {
            return Err("invalid schema name".into());
        }
        if let Some(value) = self.schemas.get(name) {
            return Ok(value.clone());
        }
        if !active.insert(name.into()) {
            return Err("cyclic schema reference".into());
        }
        let bytes = read_resource(
            &self.url(&format!("schemas/{document}.schema.json")),
            u64::MAX,
        )?
        .ok_or("missing schema")?;
        let raw: Value = sciforge_parser::json::document::from_slice(&bytes)?;
        let mut value = if fragment.is_empty() {
            raw
        } else {
            raw.pointer(fragment)
                .ok_or("missing schema fragment")?
                .clone()
        };
        self.expand(document, &mut value, active)?;
        active.remove(name);
        self.schemas.insert(name.into(), value.clone());
        Ok(value)
    }
    fn expand(
        &mut self,
        name: &str,
        value: &mut Value,
        active: &mut HashSet<String>,
    ) -> Result<()> {
        match value {
            Value::Object(map) => {
                if let Some(reference) = map.remove("$ref") {
                    let reference = reference.as_str().ok_or("invalid schema reference")?;
                    let (file, fragment) = reference.split_once('#').unwrap_or((reference, ""));
                    let mut parts: Vec<_> = name.split('/').collect();
                    if !file.is_empty() {
                        parts.pop();
                        for part in file
                            .strip_suffix(".schema.json")
                            .ok_or("unsupported schema reference")?
                            .split('/')
                        {
                            match part {
                                ".." => {
                                    parts.pop().ok_or("reference outside schemas")?;
                                }
                                x if identifier(x) => parts.push(x),
                                _ => return Err("invalid schema reference".into()),
                            }
                        }
                    }
                    let mut target = parts.join("/");
                    if !fragment.is_empty() {
                        target.push('#');
                        target.push_str(fragment);
                    }
                    let resolved = self.resolve(&target, active)?;
                    if map.is_empty() {
                        *value = resolved;
                        return Ok(());
                    }
                    return Err("unsupported sibling of schema reference".into());
                }
                for child in map.values_mut() {
                    self.expand(name, child, active)?;
                }
            }
            Value::Array(items) => {
                for child in items {
                    self.expand(name, child, active)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn validator(&mut self, name: &str) -> Result<sciforge_parser::json::schema::Validator> {
        Ok(
            sciforge_parser::json::schema::validator_for(&self.schema(name)?)
                .map_err(|e| e.to_string())?,
        )
    }
    /// Empty or missing published catalogues are reported as unavailable.
    /// Transport, format and integrity failures retain their own diagnostic.
    pub fn catalogue(&mut self) -> Result<Value> {
        self.available_catalogue()?
            .ok_or_else(|| "Dataset indisponible".into())
    }

    pub fn available_catalogue(&mut self) -> Result<Option<Value>> {
        let bytes = match read_resource(&self.url("generated/catalogue.json"), u64::MAX)? {
            Some(bytes) => {
                self.legacy_layout = false;
                bytes
            }
            None => {
                let Some(bytes) = read_resource(&self.url("catalogue.json"), u64::MAX)? else {
                    return Ok(None);
                };
                self.legacy_layout = true;
                bytes
            }
        };
        let value: Value = sciforge_parser::json::document::from_slice(&bytes)?;
        self.validator("catalogue")?
            .validate(&value)
            .map_err(|e| e.to_string())?;
        Ok(Some(value).filter(|v| {
            v["datasets"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
        }))
    }
    /// Verify generated CSV bytes against the published size and SHA-256 at this revision.
    pub fn verify_generated_csv(&mut self, id: &str, version: &str, bytes: &[u8]) -> Result<()> {
        let catalogue = self.catalogue()?;
        Self::verify_bytes(Self::entry(&catalogue, id, version)?, bytes)
    }

    fn entry<'a>(catalogue: &'a Value, id: &str, version: &str) -> Result<&'a Value> {
        let mut entries = catalogue["datasets"]
            .as_array()
            .ok_or("missing datasets")?
            .iter()
            .filter(|e| e["id"] == id && e["version"] == version);
        let entry = entries
            .next()
            .ok_or("Dataset indisponible : version absente du catalogue")?;
        if entries.next().is_some() {
            return Err("ambiguous dataset version".into());
        }
        Ok(entry)
    }

    fn verify_bytes(entry: &Value, bytes: &[u8]) -> Result<()> {
        let size = entry["size"].as_u64().ok_or("invalid size")?;
        if bytes.len() as u64 != size || entry["sha256"] != sha256_hex(bytes) {
            return Err("CSV integrity mismatch".into());
        }
        Ok(())
    }

    /// Select an exact catalogue version and verify its bytes before returning them.
    pub fn csv(&mut self, id: &str, version: &str) -> Result<Vec<u8>> {
        let catalogue = self.catalogue()?;
        let entry = Self::entry(&catalogue, id, version)?;
        let size = entry["size"].as_u64().ok_or("invalid size")?;
        let file = entry["file"].as_str().ok_or("invalid file")?;
        let url = if self.legacy_layout { self.url(file) } else { self.url(&format!("generated/{file}")) };
        let bytes =
            read_resource(&url, size)?.ok_or("Dataset indisponible : CSV absent")?;
        Self::verify_bytes(entry, &bytes)?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod generated_csv_tests {
    use super::*;
    use sciforge_parser::json::document::json;

    #[test]
    fn published_version_and_content_must_match() {
        let bytes = b"x\n1\n";
        let entry =
            json!({"id":"sample","version":"1","size":bytes.len(),"sha256":sha256_hex(bytes)});
        let catalogue = json!({"datasets":[entry.clone()]});
        let published = Repository::entry(&catalogue, "sample", "1").unwrap();
        assert!(Repository::verify_bytes(published, bytes).is_ok());
        assert!(Repository::verify_bytes(published, b"x\n2\n").is_err());
        assert!(Repository::verify_bytes(published, b"").is_err());
        assert!(Repository::entry(&catalogue, "sample", "2").is_err());
        let duplicate = json!({"datasets":[entry.clone(),entry]});
        assert!(Repository::entry(&duplicate, "sample", "1").is_err());
    }
}

#[cfg(test)]
mod offline_transport_tests {
    use super::*;
    use std::io::{self, Cursor, Read};

    #[test]
    fn resolves_pinned_schema_fragments_with_an_offline_provider() {
        fn fixture(url: &str) -> io::Result<Option<Box<dyn Read>>> {
            let bytes: &[u8] = if url
                == "https://api.github.com/repos/rayanmorel381-beep/Sciforge/commits/datasets"
            {
                br#"{"sha":"0000000000000000000000000000000000000001"}"#
            } else {
                let name = url.strip_prefix("https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/0000000000000000000000000000000000000001/")
                    .ok_or_else(||io::Error::other("unexpected dataset revision"))?;
                match name {
                    "schemas/domain/sample.schema.json" => {
                        br##"{"$ref":"../shared.schema.json#/$defs/number"}"##
                    }
                    "schemas/shared.schema.json" => br#"{"$defs":{"number":{"type":"number"}}}"#,
                    "generated/catalogue.json" | "catalogue.json" => return Ok(None),
                    _ => return Err(io::Error::other("unexpected path")),
                }
            };
            Ok(Some(Box::new(Cursor::new(bytes))))
        }
        sciforge_lib::dataset::install_resource_provider(fixture).unwrap();
        let mut repo = Repository::main_branch().unwrap();
        assert!(repo.available_catalogue().unwrap().is_none());
        let validator = repo.validator("domain/sample").unwrap();
        assert!(validator.validate(&Value::Number("7".into())).is_ok());
        assert!(validator.validate(&Value::String("7".into())).is_err());
    }
}
