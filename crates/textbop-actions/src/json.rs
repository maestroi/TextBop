use super::{param_usize, SimpleAction};
use textbop_core::{Action, ActionError, ActionOutput};
use textbop_core::{ParamSpec, ParamType};

fn sort_keys(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(map) => {
            for (_, val) in map.iter_mut() {
                sort_keys(val);
            }
            let mut entries: Vec<(String, serde_json::Value)> =
                map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            *map = entries.into_iter().collect();
        }
        serde_json::Value::Array(arr) => {
            for val in arr.iter_mut() {
                sort_keys(val);
            }
        }
        _ => {}
    }
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(
            SimpleAction::new(
                "json-format",
                "Format JSON",
                "Pretty-print JSON with 2-space indent",
                "json",
                &["json", "format", "pretty"],
                |input, params| {
                    let indent = param_usize(params, "indent").unwrap_or(2).min(8);
                    let v: serde_json::Value = serde_json::from_str(input)
                        .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                    let mut out = String::new();
                    write_indent(&v, &mut out, indent, 0)?;
                    Ok(ActionOutput::new(out))
                },
            )
            .params(vec![ParamSpec {
                name: "indent",
                label: "Indent",
                description: "Indentation spaces (1-8)",
                ty: ParamType::Int,
                default: Some(serde_json::json!(2)),
                required: false,
                min: Some(1.0),
                max: Some(8.0),
                sensitive: false,
            }]),
        ),
        Box::new(SimpleAction::new(
            "json-minify",
            "Minify JSON",
            "Remove whitespace from JSON",
            "json",
            &["json", "minify"],
            |input, _| {
                let v: serde_json::Value = serde_json::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                serde_json::to_string(&v)
                    .map(ActionOutput::new)
                    .map_err(|e| ActionError::new(e.to_string()))
            },
        )),
        Box::new(
            SimpleAction::new(
                "json-validate",
                "Validate JSON",
                "Check that input is valid JSON",
                "json",
                &["json", "validate", "check"],
                |input, _| {
                    let v: serde_json::Value = serde_json::from_str(input)
                        .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                    let kind = match v {
                        serde_json::Value::Object(_) => "object",
                        serde_json::Value::Array(_) => "array",
                        serde_json::Value::String(_) => "string",
                        serde_json::Value::Number(_) => "number",
                        serde_json::Value::Bool(_) => "boolean",
                        serde_json::Value::Null => "null",
                    };
                    Ok(ActionOutput::new(input).with_info(format!("valid JSON ({kind})")))
                },
            )
            .kind(textbop_core::ActionKind::Validator),
        ),
        Box::new(SimpleAction::new(
            "json-sort-keys",
            "Sort JSON Keys",
            "Sort object keys recursively",
            "json",
            &["json", "sort", "keys"],
            |input, _| {
                let mut v: serde_json::Value = serde_json::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                sort_keys(&mut v);
                serde_json::to_string_pretty(&v)
                    .map(ActionOutput::new)
                    .map_err(|e| ActionError::new(e.to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "json-escape",
            "Escape JSON String",
            "Escape a string as a JSON string literal",
            "json",
            &["json", "escape"],
            |input, _| {
                serde_json::to_string(input)
                    .map(ActionOutput::new)
                    .map_err(|e| ActionError::new(e.to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "json-unescape",
            "Unescape JSON String",
            "Unescape a JSON string literal",
            "json",
            &["json", "unescape"],
            |input, _| {
                let s: String = serde_json::from_str(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid JSON string: {e}")))?;
                Ok(ActionOutput::new(s))
            },
        )),
    ]
}

fn write_indent(
    v: &serde_json::Value,
    out: &mut String,
    indent: usize,
    depth: usize,
) -> Result<(), ActionError> {
    if depth > 200 {
        return Err(ActionError::new("JSON nesting too deep"));
    }
    let pad = " ".repeat(indent * depth);
    let pad1 = " ".repeat(indent * (depth + 1));
    match v {
        serde_json::Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return Ok(());
            }
            out.push_str("{\n");
            let entries: Vec<(&String, &serde_json::Value)> = map.iter().collect();
            for (i, (k, val)) in entries.iter().enumerate() {
                out.push_str(&pad1);
                out.push_str(
                    &serde_json::to_string(k).map_err(|e| ActionError::new(e.to_string()))?,
                );
                out.push_str(": ");
                write_indent(val, out, indent, depth + 1)?;
                if i + 1 < entries.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&pad);
            out.push('}');
            Ok(())
        }
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                out.push_str("[]");
                return Ok(());
            }
            out.push_str("[\n");
            for (i, val) in arr.iter().enumerate() {
                out.push_str(&pad1);
                write_indent(val, out, indent, depth + 1)?;
                if i + 1 < arr.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&pad);
            out.push(']');
            Ok(())
        }
        other => {
            out.push_str(&other.to_string());
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, input: &str) -> Result<String, String> {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == id).unwrap();
        a.run(input, &serde_json::json!({}))
            .map(|o| o.text)
            .map_err(|e| e.message)
    }

    #[test]
    fn format_and_minify() {
        let out = run("json-format", "{\"a\":1}").unwrap();
        assert!(out.contains("\n"));
        assert_eq!(run("json-minify", "{\"a\": 1}").unwrap(), "{\"a\":1}");
    }

    #[test]
    fn validate_rejects_garbage() {
        assert!(run("json-validate", "not json").is_err());
    }

    #[test]
    fn sort_keys_recursive() {
        let out = run("json-sort-keys", "{\"b\":{\"y\":1,\"x\":2},\"a\":1}").unwrap();
        assert!(out.find("\"a\"").unwrap() < out.find("\"b\"").unwrap());
        assert!(out.find("\"x\"").unwrap() < out.find("\"y\"").unwrap());
    }

    #[test]
    fn escape_unescape_roundtrip() {
        let esc = run("json-escape", "a\"b\nc").unwrap();
        assert_eq!(run("json-unescape", &esc).unwrap(), "a\"b\nc");
    }
}
