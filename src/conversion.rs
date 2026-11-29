use serde_json::{Map, Value};

pub(crate) fn flatten(value: &Value, prefix: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}__{k}")
                };
                flatten(v, &key, out);
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                flatten(v, &format!("{prefix}__{i}"), out);
            }
        }
        Value::Null => {} // null can't be stored in config
        scalar => {
            // Escape line breaks so the value stays one line (valid for .env files)
            let value = scalar
                .as_str()
                .map(|s| {
                    s.replace('\r', "\\r")
                        .replace('\n', "\\n")
                        .replace('\t', "\\t")
                })
                .unwrap_or_else(|| scalar.to_string());
            out.push(format!("{prefix}={value}"));
        }
    }
}

pub(crate) fn convert(input: &str) -> (String, usize) {
    match serde_json::from_str::<Value>(input) {
        Ok(root) => {
            let mut out = Vec::new();
            flatten(&root, "", &mut out);
            (out.join("\n"), out.len())
        }
        Err(e) => (e.to_string(), 0),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Direction {
    #[default]
    JsonToEnv,
    EnvToJson,
}

impl Direction {
    pub(crate) fn detect(input: &str) -> Self {
        match input
            .trim_start_matches('\u{feff}')
            .trim_start()
            .chars()
            .next()
        {
            Some('{') | Some('[') => Self::JsonToEnv,
            Some(_) => Self::EnvToJson,
            None => Self::JsonToEnv,
        }
    }

    pub(crate) fn input_title(self) -> &'static str {
        match self {
            Self::JsonToEnv => "appsettings.json",
            Self::EnvToJson => "ENV",
        }
    }

    pub(crate) fn output_title(self) -> &'static str {
        match self {
            Self::JsonToEnv => "ENV",
            Self::EnvToJson => "appsettings.json",
        }
    }

    pub(crate) fn input_placeholder(self) -> &'static str {
        match self {
            Self::JsonToEnv => "Paste your appsettings.json here...",
            Self::EnvToJson => "Paste your .env variables here...",
        }
    }

    pub(crate) fn output_placeholder(self) -> &'static str {
        match self {
            Self::JsonToEnv => "Converted ENV appears here...",
            Self::EnvToJson => "Converted JSON appears here...",
        }
    }

    pub(crate) fn save_label(self) -> &'static str {
        match self {
            Self::JsonToEnv => "Save as .env",
            Self::EnvToJson => "Save as .json",
        }
    }

    pub(crate) fn error_label(self) -> &'static str {
        match self {
            Self::JsonToEnv => "Invalid JSON",
            Self::EnvToJson => "Invalid ENV",
        }
    }
}

/// Quoted values lose their quotes; booleans and numbers become JSON scalars.
fn parse_env_value(raw: &str) -> Value {
    let trimmed = raw.trim();
    let value = if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };

    match value {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => match value.parse::<i64>() {
            Ok(n) => Value::Number(n.into()),
            Err(_) => match value.parse::<f64>() {
                Ok(n) => serde_json::Number::from_f64(n)
                    .map(Value::Number)
                    .unwrap_or_else(|| Value::String(value.to_string())),
                Err(_) => Value::String(value.to_string()),
            },
        },
    }
}

fn insert_env_key(root: &mut Map<String, Value>, key: &str, value: Value) -> Result<(), String> {
    let parts: Vec<&str> = key.split("__").collect();
    let mut map = root;
    for part in &parts[..parts.len() - 1] {
        if part.is_empty() {
            return Err(format!("Invalid key: {key}"));
        }
        let entry = map
            .entry((*part).to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        map = match entry {
            Value::Object(nested) => nested,
            _ => return Err(format!("Conflicting key: {key}")),
        };
    }
    let leaf = parts[parts.len() - 1];
    if leaf.is_empty() {
        return Err(format!("Invalid key: {key}"));
    }
    map.insert(leaf.to_string(), value);
    Ok(())
}

/// Contiguous numeric keys from 0 are an array; sparse ones stay an object.
fn collapse_arrays(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for nested in map.values_mut() {
                collapse_arrays(nested);
            }
            let keys: Vec<String> = map.keys().cloned().collect();
            if !keys.is_empty()
                && keys
                    .iter()
                    .enumerate()
                    .all(|(i, key)| *key == i.to_string())
            {
                let items: Vec<Value> = (0..keys.len())
                    .filter_map(|i| map.remove(&i.to_string()))
                    .collect();
                *value = Value::Array(items);
            }
        }
        Value::Array(items) => {
            for item in items {
                collapse_arrays(item);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

pub(crate) fn unflatten_env(input: &str) -> Result<(String, usize), String> {
    let mut root = Map::new();
    let mut count = 0;
    for (index, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line
            .strip_prefix("export ")
            .map(str::trim_start)
            .unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "Invalid ENV line {}: expected KEY=value",
                index + 1
            ));
        };
        insert_env_key(&mut root, key.trim(), parse_env_value(value))?;
        count += 1;
    }

    let mut json = Value::Object(root);
    collapse_arrays(&mut json);
    let output = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?;
    Ok((output, count))
}

/// Only `Valid` can produce text for Copy/Save; errors stay in their own state.
#[derive(Clone, Debug, Default)]
pub(crate) enum Conversion {
    #[default]
    Empty,
    Valid {
        output: String,
        count: usize,
    },
    Invalid {
        error: String,
    },
}

impl Conversion {
    pub(crate) fn from_input(input: &str) -> Self {
        if input.trim().is_empty() {
            return Self::Empty;
        }
        match Direction::detect(input) {
            Direction::JsonToEnv => match serde_json::from_str::<Value>(input) {
                Ok(root) => {
                    let mut out = Vec::new();
                    flatten(&root, "", &mut out);
                    Self::Valid {
                        output: out.join("\n"),
                        count: out.len(),
                    }
                }
                // convert() preserves the legacy error text used by the tests
                Err(_) => Self::Invalid {
                    error: convert(input).0,
                },
            },
            Direction::EnvToJson => match unflatten_env(input) {
                Ok((output, count)) => Self::Valid { output, count },
                Err(error) => Self::Invalid { error },
            },
        }
    }

    pub(crate) fn output(&self) -> Option<&str> {
        match self {
            Self::Valid { output, .. } => Some(output),
            _ => None,
        }
    }

    pub(crate) fn count(&self) -> usize {
        match self {
            Self::Valid { count, .. } => *count,
            _ => 0,
        }
    }

    pub(crate) fn error(&self) -> Option<&str> {
        match self {
            Self::Invalid { error } => Some(error),
            _ => None,
        }
    }
}

/// A file from Windows editors often starts with a BOM; strip it before parsing.
pub(crate) fn normalize_file(content: &str) -> &str {
    content.trim_start_matches('\u{feff}').trim()
}

#[cfg(test)]
mod tests {
    use super::{Conversion, Direction, convert, normalize_file, unflatten_env};

    #[test]
    fn flattens_nested_arrays_and_skips_null() {
        let json = r#"{
            "ConnectionStrings": { "Default": "Server=db" },
            "AllowedHosts": ["a", "b"],
            "Feature": null
        }"#;
        let (out, count) = convert(json);
        assert!(out.contains("ConnectionStrings__Default=Server=db"));
        assert!(out.contains("AllowedHosts__0=a"));
        assert!(out.contains("AllowedHosts__1=b"));
        assert!(!out.contains("Feature"));
        assert_eq!(count, 3);
    }

    #[test]
    fn escapes_line_breaks_and_tabs() {
        let json = r#"{"Log": "Line 1\nLine 2\r\nLine 3\tTab", "Path": "C:\\data"}"#;
        let (out, _) = convert(json);
        assert!(out.contains("Log=Line 1\\nLine 2\\r\\nLine 3\\tTab"));
        assert!(out.contains("Path=C:\\data"));
    }

    #[test]
    fn reports_parse_error() {
        let (out, count) = convert("{ not json");
        assert!(out.contains("line"));
        assert_eq!(count, 0);
    }

    #[test]
    fn invalid_input_has_no_output() {
        let conversion = Conversion::from_input("{ not json");
        assert!(conversion.output().is_none());
    }

    #[test]
    fn invalid_input_keeps_error_separate() {
        let conversion = Conversion::from_input("{ not json");
        assert!(conversion.error().unwrap().contains("line"));
    }

    #[test]
    fn valid_input_exposes_output() {
        let conversion = Conversion::from_input(r#"{"A": {"B": "c"}}"#);
        assert_eq!(conversion.output(), Some("A__B=c"));
    }

    #[test]
    fn empty_input_is_empty_state() {
        let conversion = Conversion::from_input("  \n  ");
        assert!(matches!(conversion, Conversion::Empty));
    }

    #[test]
    fn bom_and_surrounding_whitespace_are_stripped() {
        assert_eq!(normalize_file("\u{feff}  {\"A\": 1}\n"), "{\"A\": 1}");
    }

    #[test]
    fn json_input_is_detected_as_forward_direction() {
        assert_eq!(Direction::detect(r#" {"A": 1}"#), Direction::JsonToEnv);
    }

    #[test]
    fn env_input_is_detected_as_reverse_direction() {
        assert_eq!(Direction::detect("A=1\nB=2"), Direction::EnvToJson);
    }

    #[test]
    fn empty_input_defaults_to_forward_direction() {
        assert_eq!(Direction::detect("  "), Direction::JsonToEnv);
    }

    #[test]
    fn unflatten_restores_nested_objects() {
        let (json, _) = unflatten_env("ConnectionStrings__Default=Server=db").unwrap();
        assert!(json.contains("\"ConnectionStrings\": {\n    \"Default\": \"Server=db\""));
    }

    #[test]
    fn unflatten_builds_arrays_from_contiguous_indices() {
        let (json, _) = unflatten_env("Items__0=a\nItems__1=b").unwrap();
        assert!(json.contains("\"Items\": [\n    \"a\",\n    \"b\"\n  ]"));
    }

    #[test]
    fn unflatten_keeps_sparse_indices_as_object() {
        let (json, _) = unflatten_env("Items__0=a\nItems__2=c").unwrap();
        assert!(json.contains("\"0\": \"a\""));
        assert!(json.contains("\"2\": \"c\""));
    }

    #[test]
    fn unflatten_infers_booleans_and_numbers() {
        let (json, _) = unflatten_env("Enabled=true\nPort=8080").unwrap();
        assert!(json.contains("\"Enabled\": true"));
        assert!(json.contains("\"Port\": 8080"));
    }

    #[test]
    fn unflatten_keeps_escape_sequences_literal() {
        let (json, _) = unflatten_env(r"Path=C:\data").unwrap();
        assert!(json.contains(r"C:\\data"));
    }

    #[test]
    fn unflatten_ignores_comments_and_strips_quotation_marks() {
        let (json, count) = unflatten_env("# note\n\nNAME=\"a value\"").unwrap();
        assert!(json.contains("\"NAME\": \"a value\""));
        assert_eq!(count, 1);
    }

    #[test]
    fn unflatten_reports_the_line_number_without_an_equals_sign() {
        let error = unflatten_env("A=1\nbroken").unwrap_err();
        assert!(error.contains("line 2"));
    }

    #[test]
    fn unflatten_rejects_a_path_that_conflicts_with_a_scalar() {
        let error = unflatten_env("A=1\nA__B=2").unwrap_err();
        assert!(error.contains("Conflicting key"));
    }

    #[test]
    fn reverse_input_produces_a_valid_conversion() {
        let conversion = Conversion::from_input("Enabled=true");
        assert!(conversion.output().unwrap().contains("\"Enabled\": true"));
    }
}
