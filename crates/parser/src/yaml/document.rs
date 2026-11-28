use crate::{json, yaml};
pub fn parse(bytes: &[u8]) -> Result<json::document::Value, String> {
    fn owned(value: yaml::YamlValue<'_>) -> json::document::Value {
        use json::document::Value;
        use yaml::YamlValue;
        match value {
            YamlValue::Null => Value::Null,
            YamlValue::Bool(value) => Value::Bool(value),
            YamlValue::Number(value) => Value::Number(value.to_string()),
            YamlValue::String(value) => Value::String(value.to_owned()),
            YamlValue::Sequence(values) => Value::Array(values.into_iter().map(owned).collect()),
            YamlValue::Mapping(entries) => Value::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (key.to_owned(), owned(value)))
                    .collect(),
            ),
        }
    }
    yaml::parse_yaml(bytes).map(owned).map_err(|error| {
        let position = error.line_column(bytes);
        format!(
            "YAML line {}, column {}: {:?}",
            position.line, position.column, error.kind
        )
    })
}
