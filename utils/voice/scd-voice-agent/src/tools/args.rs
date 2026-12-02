use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Number, Value};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

pub const ARG_TEXT_MAX: usize = 200;

pub trait Args: Sized + DeserializeOwned {
    fn schema() -> ArgsSchema;
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyArgs {}

impl Args for EmptyArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::empty()
    }
}

fn read_text(raw: &Value, spec: &ArgSpec) -> Option<Value> {
    let raw = raw.as_str()?;
    let value: String = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(ARG_TEXT_MAX)
        .collect();
    if value.is_empty() {
        return None;
    }
    let Some(options) = &spec.options else {
        return Some(Value::String(value));
    };
    let lower = value.to_lowercase();
    options
        .iter()
        .find(|option| option.to_lowercase() == lower)
        .cloned()
        .map(Value::String)
}

fn read_number(raw: &Value, whole: bool) -> Option<Value> {
    let value = match raw {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return None;
            }
            trimmed.parse::<f64>().ok()?
        }
        _ => return None,
    };
    if !value.is_finite() {
        return None;
    }
    if whole {
        Some(Value::Number(Number::from(value.round() as i64)))
    } else {
        Number::from_f64(value).map(Value::Number)
    }
}

fn read_flag(raw: &Value) -> Option<Value> {
    match raw {
        Value::Bool(flag) => Some(Value::Bool(*flag)),
        Value::String(text) if text == "true" => Some(Value::Bool(true)),
        Value::String(text) if text == "false" => Some(Value::Bool(false)),
        _ => None,
    }
}

fn read_field(raw: &Value, spec: &ArgSpec) -> Option<Value> {
    match spec.kind {
        ArgType::String => read_text(raw, spec),
        ArgType::Boolean => read_flag(raw),
        ArgType::Number => read_number(raw, false),
        ArgType::Integer => read_number(raw, true),
    }
}

pub fn clean_args(schema: &ArgsSchema, raw: &Value) -> Result<Map<String, Value>, String> {
    let empty = Map::new();
    let given = raw.as_object().unwrap_or(&empty);
    let mut out = Map::new();
    for (name, value) in given {
        if !schema.properties.contains_key(name) {
            out.insert(name.clone(), value.clone());
        }
    }
    for (name, spec) in &schema.properties {
        let value = given.get(name);
        let missing = matches!(value, None | Some(Value::Null));
        if missing {
            if schema.required.iter().any(|req| req == name) {
                return Err(format!("bad_args:{name}"));
            }
            continue;
        }
        let Some(cleaned) = value.and_then(|v| read_field(v, spec)) else {
            return Err(format!("bad_args:{name}"));
        };
        out.insert(name.clone(), cleaned);
    }
    Ok(out)
}

pub fn parse_args<T: Args>(raw: &Value) -> Result<(T, Map<String, Value>), String> {
    let schema = T::schema();
    let cleaned = clean_args(&schema, raw)?;
    match serde_json::from_value::<T>(Value::Object(cleaned.clone())) {
        Ok(parsed) => Ok((parsed, cleaned)),
        Err(_) => {
            if let Some(unknown) = cleaned
                .keys()
                .find(|key| !schema.properties.contains_key(*key))
            {
                return Err(format!("bad_args:{unknown}"));
            }
            Err("bad_args".to_owned())
        }
    }
}
