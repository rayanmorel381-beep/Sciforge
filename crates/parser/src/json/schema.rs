//! Validation for the JSON Schema vocabulary used by SciForge dataset profiles.
//! Schema references must be resolved by the caller before compilation.
use super::document::Value;
use std::collections::BTreeMap;
// Only accept patterns whose semantics the dataset validator implements.
enum Pattern {
    Sha256,
    CsvResourcePath,
}

impl Pattern {
    fn compile(pattern: &str) -> Result<Self, String> {
        match pattern {
            "^[a-f0-9]{64}$" => Ok(Self::Sha256),
            r"^[A-Za-z0-9_-]+(?:/[A-Za-z0-9_-]+)*/[A-Za-z0-9_-]+\.csv$" => {
                Ok(Self::CsvResourcePath)
            }
            _ => Err(format!("unsupported schema pattern {pattern}")),
        }
    }

    fn is_match(&self, value: &str) -> bool {
        match self {
            Self::Sha256 => {
                value.len() == 64
                    && value
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            }
            Self::CsvResourcePath => value.strip_suffix(".csv").is_some_and(|path| {
                path.contains('/')
                    && path.split('/').all(|part| {
                        !part.is_empty()
                            && part
                                .bytes()
                                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                    })
            }),
        }
    }
}

pub struct Validator {
    root: Value,
    patterns: BTreeMap<String, Pattern>,
}
pub fn validator_for(schema: &Value) -> Result<Validator, String> {
    let mut patterns = BTreeMap::new();
    fn check(s: &Value, patterns: &mut BTreeMap<String, Pattern>) -> Result<(), String> {
        if matches!(s, Value::Bool(_)) {
            return Ok(());
        }
        for (k, v) in s.as_object().ok_or("expected schema object")? {
            match k.as_str() {
                "pattern" => {
                    let p = v.as_str().ok_or("invalid pattern")?;
                    patterns.insert(p.into(), Pattern::compile(p)?);
                }
                "properties" => {
                    for sub in v.as_object().ok_or("invalid properties")?.values() {
                        check(sub, patterns)?
                    }
                }
                "additionalProperties" | "if" | "then" | "items" => check(v, patterns)?,
                "allOf" | "anyOf" | "oneOf" => {
                    for sub in v.as_array().ok_or("invalid schema alternatives")? {
                        check(sub, patterns)?
                    }
                }
                "$schema" | "title" | "type" | "minimum" | "maximum" | "exclusiveMinimum"
                | "required" | "enum" | "const" | "minLength" | "minItems" | "maxItems"
                | "uniqueItems" | "minProperties" => {}
                other => return Err(format!("unsupported schema keyword {other}")),
            }
        }
        Ok(())
    }
    check(schema, &mut patterns)?;
    Ok(Validator {
        root: schema.clone(),
        patterns,
    })
}
fn kind(v: &Value, t: &str) -> bool {
    match t {
        "number" => v.as_f64().is_some(),
        "integer" => v.as_f64().is_some_and(|n| n.fract() == 0.),
        "object" => v.as_object().is_some(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "boolean" => matches!(v, Value::Bool(_)),
        "null" => matches!(v, Value::Null),
        _ => false,
    }
}
impl Validator {
    pub fn validate(&self, v: &Value) -> Result<(), String> {
        self.visit(&self.root, v)
            .map_err(|s| format!("schema validation: {s}"))
    }
    fn visit(&self, s: &Value, v: &Value) -> Result<(), String> {
        if let Value::Bool(b) = s {
            return if *b {
                Ok(())
            } else {
                Err("forbidden value".into())
            };
        }
        if let Some(t) = s.get("type") {
            let ok = if let Some(types) = t.as_array() {
                types.iter().any(|t| kind(v, t.as_str().unwrap_or("")))
            } else {
                kind(v, t.as_str().unwrap_or(""))
            };
            if !ok {
                return Err(format!("expected {t}"));
            }
        }
        if s.get("const").is_some_and(|c| c != v)
            || s["enum"].as_array().is_some_and(|a| !a.contains(v))
        {
            return Err("value outside permitted choices".into());
        }
        if let Some(x) = v.as_f64() {
            if s["minimum"].as_f64().is_some_and(|n| x < n)
                || s["maximum"].as_f64().is_some_and(|n| x > n)
                || s["exclusiveMinimum"].as_f64().is_some_and(|n| x <= n)
            {
                return Err("number outside bounds".into());
            }
        }
        if let Some(text) = v.as_str() {
            if s["minLength"]
                .as_u64()
                .is_some_and(|n| (text.chars().count() as u64) < n)
                || s["pattern"]
                    .as_str()
                    .is_some_and(|p| !self.patterns[p].is_match(text))
            {
                return Err("invalid string".into());
            }
        }
        if let Some(a) = v.as_array() {
            if s["minItems"].as_u64().is_some_and(|n| (a.len() as u64) < n)
                || s["maxItems"].as_u64().is_some_and(|n| a.len() as u64 > n)
            {
                return Err("array length".into());
            }
            for (i, x) in a.iter().enumerate() {
                if let Some(item) = s.get("items") {
                    self.visit(item, x).map_err(|e| format!("[{i}]: {e}"))?
                }
                if matches!(s["uniqueItems"], Value::Bool(true)) && a[..i].contains(x) {
                    return Err("duplicate item".into());
                }
            }
        }
        if let Some(m) = v.as_object() {
            if s["minProperties"]
                .as_u64()
                .is_some_and(|n| (m.len() as u64) < n)
            {
                return Err("too few properties".into());
            }
            if let Some(required) = s["required"].as_array() {
                for key in required {
                    let k = key.as_str().ok_or("invalid required key")?;
                    if !m.contains_key(k) {
                        return Err(format!("missing {k}"));
                    }
                }
            }
            for (k, x) in m {
                if let Some(sub) = s["properties"]
                    .get(k)
                    .or_else(|| s.get("additionalProperties"))
                {
                    self.visit(sub, x).map_err(|e| format!("{k}: {e}"))?
                }
            }
        }
        for k in ["allOf", "oneOf", "anyOf"] {
            if let Some(a) = s[k].as_array() {
                let n = a.iter().filter(|sub| self.visit(sub, v).is_ok()).count();
                if (k == "allOf" && n != a.len())
                    || (k == "oneOf" && n != 1)
                    || (k == "anyOf" && n == 0)
                {
                    return Err(k.into());
                }
            }
        }
        if let (Some(cond), Some(then)) = (s.get("if"), s.get("then")) {
            if self.visit(cond, v).is_ok() {
                self.visit(then, v)?
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_corrupt_entries_and_unsupported_constraints() {
        let schema = crate::json!({"type":"object","required":["sha"],"properties":{"sha":{"type":"string","pattern":"^[a-f0-9]{64}$"}},"additionalProperties":false});
        let validator = validator_for(&schema).unwrap();
        assert!(validator.validate(&crate::json!({"sha":"x"})).is_err());
        assert!(validator.validate(&crate::json!({})).is_err());
        assert!(
            validator
                .validate(&crate::json!({"sha":"a".repeat(64)}))
                .is_ok()
        );
        assert!(validator_for(&crate::json!({"unsupported":true})).is_err());
    }
}
