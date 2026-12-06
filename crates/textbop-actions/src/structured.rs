use textbop_core::{Action, ActionError, ActionOutput};

use super::SimpleAction;

fn err<T>(msg: impl Into<String>) -> Result<T, ActionError> {
    Err(ActionError::new(msg))
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "json-to-yaml",
            "JSON to YAML",
            "Convert JSON to YAML",
            "structured",
            &["json", "yaml", "convert"],
            |input, _| {
                let v: serde_json::Value = serde_json::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                let yaml = serde_yaml::to_string(&v)
                    .map_err(|e| ActionError::new(format!("YAML conversion failed: {e}")))?;
                Ok(ActionOutput::new(yaml))
            },
        )),
        Box::new(SimpleAction::new(
            "yaml-to-json",
            "YAML to JSON",
            "Convert YAML to JSON",
            "structured",
            &["yaml", "json", "convert"],
            |input, _| {
                let v: serde_yaml::Value = serde_yaml::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid YAML: {e}")))?;
                let json = serde_json::to_string_pretty(
                    &serde_json::to_value(v)
                        .map_err(|e| ActionError::new(format!("JSON conversion failed: {e}")))?,
                )
                .map_err(|e| ActionError::new(format!("JSON conversion failed: {e}")))?;
                Ok(ActionOutput::new(json))
            },
        )),
        Box::new(
            SimpleAction::new(
                "yaml-validate",
                "Validate YAML",
                "Check that input is valid YAML",
                "structured",
                &["yaml", "validate"],
                |input, _| {
                    let _: serde_yaml::Value = serde_yaml::from_str(input)
                        .map_err(|e| ActionError::new(format!("invalid YAML: {e}")))?;
                    Ok(ActionOutput::new(input).with_info("valid YAML"))
                },
            )
            .kind(textbop_core::ActionKind::Validator),
        ),
        Box::new(SimpleAction::new(
            "yaml-format",
            "Format YAML",
            "Re-format YAML with consistent indentation",
            "structured",
            &["yaml", "format"],
            |input, _| {
                let v: serde_yaml::Value = serde_yaml::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid YAML: {e}")))?;
                let yaml = serde_yaml::to_string(&v)
                    .map_err(|e| ActionError::new(format!("YAML conversion failed: {e}")))?;
                Ok(ActionOutput::new(yaml))
            },
        )),
        Box::new(SimpleAction::new(
            "json-to-toml",
            "JSON to TOML",
            "Convert JSON to TOML",
            "structured",
            &["json", "toml", "convert"],
            |input, _| {
                let v: serde_json::Value = serde_json::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                let toml_str = toml::to_string_pretty(&v)
                    .map_err(|e| ActionError::new(format!("TOML conversion failed: {e}")))?;
                Ok(ActionOutput::new(toml_str))
            },
        )),
        Box::new(SimpleAction::new(
            "toml-to-json",
            "TOML to JSON",
            "Convert TOML to JSON",
            "structured",
            &["toml", "json", "convert"],
            |input, _| {
                let v: toml::Value = input
                    .parse()
                    .map_err(|e| ActionError::new(format!("invalid TOML: {e}")))?;
                let json = serde_json::to_string_pretty(&v)
                    .map_err(|e| ActionError::new(format!("JSON conversion failed: {e}")))?;
                Ok(ActionOutput::new(json))
            },
        )),
        Box::new(
            SimpleAction::new(
                "toml-validate",
                "Validate TOML",
                "Check that input is valid TOML",
                "structured",
                &["toml", "validate"],
                |input, _| {
                    let _: toml::Value = input
                        .parse()
                        .map_err(|e| ActionError::new(format!("invalid TOML: {e}")))?;
                    Ok(ActionOutput::new(input).with_info("valid TOML"))
                },
            )
            .kind(textbop_core::ActionKind::Validator),
        ),
        Box::new(SimpleAction::new(
            "toml-format",
            "Format TOML",
            "Re-format TOML with consistent indentation",
            "structured",
            &["toml", "format"],
            |input, _| {
                let v: toml::Value = input
                    .parse()
                    .map_err(|e| ActionError::new(format!("invalid TOML: {e}")))?;
                let out = toml::to_string_pretty(&v)
                    .map_err(|e| ActionError::new(format!("TOML conversion failed: {e}")))?;
                Ok(ActionOutput::new(out))
            },
        )),
        Box::new(SimpleAction::new(
            "csv-to-json",
            "CSV to JSON",
            "Convert CSV to JSON array of objects",
            "structured",
            &["csv", "json", "convert"],
            |input, _| {
                let mut rdr = csv::Reader::from_reader(input.as_bytes());
                let headers = rdr
                    .headers()
                    .map_err(|e| ActionError::new(format!("invalid CSV: {e}")))?
                    .clone();
                let mut rows = Vec::new();
                for rec in rdr.records() {
                    let rec = rec.map_err(|e| ActionError::new(format!("invalid CSV: {e}")))?;
                    let mut obj = serde_json::Map::new();
                    for (i, h) in headers.iter().enumerate() {
                        obj.insert(
                            h.to_string(),
                            serde_json::Value::String(rec.get(i).unwrap_or("").to_string()),
                        );
                    }
                    rows.push(serde_json::Value::Object(obj));
                }
                Ok(ActionOutput::new(
                    serde_json::to_string_pretty(&rows)
                        .map_err(|e| ActionError::new(format!("JSON conversion failed: {e}")))?,
                ))
            },
        )),
        Box::new(SimpleAction::new(
            "json-to-csv",
            "JSON to CSV",
            "Convert JSON array of objects to CSV",
            "structured",
            &["json", "csv", "convert"],
            |input, _| {
                let v: serde_json::Value = serde_json::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                let arr = v
                    .as_array()
                    .ok_or_else(|| ActionError::new("expected a JSON array of objects"))?;
                let mut headers: Vec<String> = Vec::new();
                for row in arr {
                    if let Some(obj) = row.as_object() {
                        for k in obj.keys() {
                            if !headers.contains(k) {
                                headers.push(k.clone());
                            }
                        }
                    }
                }
                let mut wtr = csv::Writer::from_writer(Vec::new());
                wtr.write_record(&headers)
                    .map_err(|e| ActionError::new(format!("CSV error: {e}")))?;
                for row in arr {
                    let obj = row
                        .as_object()
                        .ok_or_else(|| ActionError::new("expected a JSON array of objects"))?;
                    let rec: Vec<String> = headers
                        .iter()
                        .map(|h| match obj.get(h) {
                            Some(serde_json::Value::String(s)) => s.clone(),
                            Some(other) => other.to_string(),
                            None => String::new(),
                        })
                        .collect();
                    wtr.write_record(&rec)
                        .map_err(|e| ActionError::new(format!("CSV error: {e}")))?;
                }
                let bytes = wtr
                    .into_inner()
                    .map_err(|e| ActionError::new(format!("CSV error: {e}")))?;
                String::from_utf8(bytes)
                    .map(ActionOutput::new)
                    .map_err(|e| ActionError::new(format!("CSV error: {e}")))
            },
        )),
        Box::new(SimpleAction::new(
            "csv-to-markdown",
            "CSV to Markdown Table",
            "Convert CSV to a Markdown table",
            "structured",
            &["csv", "markdown", "table"],
            |input, _| {
                let mut rdr = csv::Reader::from_reader(input.as_bytes());
                let headers = rdr
                    .headers()
                    .map_err(|e| ActionError::new(format!("invalid CSV: {e}")))?
                    .clone();
                let mut out = String::new();
                out.push('|');
                for h in headers.iter() {
                    out.push_str(&format!(" {h} |"));
                }
                out.push('\n');
                out.push('|');
                for _ in headers.iter() {
                    out.push_str(" --- |");
                }
                out.push('\n');
                for rec in rdr.records() {
                    let rec = rec.map_err(|e| ActionError::new(format!("invalid CSV: {e}")))?;
                    out.push('|');
                    for cell in rec.iter() {
                        out.push_str(&format!(" {} |", cell.replace('|', "\\|")));
                    }
                    out.push('\n');
                }
                Ok(ActionOutput::new(out))
            },
        )),
        Box::new(SimpleAction::new(
            "tsv-to-csv",
            "TSV to CSV",
            "Convert TSV to CSV",
            "structured",
            &["tsv", "csv", "convert"],
            |input, _| {
                let mut rdr = csv::ReaderBuilder::new()
                    .delimiter(b'\t')
                    .from_reader(input.as_bytes());
                let mut wtr = csv::Writer::from_writer(Vec::new());
                for rec in rdr.records() {
                    let rec = rec.map_err(|e| ActionError::new(format!("invalid TSV: {e}")))?;
                    wtr.write_record(&rec)
                        .map_err(|e| ActionError::new(format!("CSV error: {e}")))?;
                }
                let bytes = wtr
                    .into_inner()
                    .map_err(|e| ActionError::new(format!("CSV error: {e}")))?;
                String::from_utf8(bytes)
                    .map(ActionOutput::new)
                    .map_err(|e| ActionError::new(format!("CSV error: {e}")))
            },
        )),
        Box::new(SimpleAction::new(
            "xml-format",
            "Format XML",
            "Pretty-print XML",
            "structured",
            &["xml", "format"],
            |input, _| {
                let mut reader = quick_xml::Reader::from_str(input);
                reader.config_mut().trim_text(false);
                let mut out = String::new();
                let mut depth = 0usize;
                let mut buf = Vec::new();
                loop {
                    match reader.read_event_into(&mut buf) {
                        Ok(quick_xml::events::Event::Start(e)) => {
                            out.push_str(&"  ".repeat(depth));
                            out.push('<');
                            out.push_str(std::str::from_utf8(e.name().as_ref()).unwrap_or(""));
                            for attr in e.attributes().flatten() {
                                out.push(' ');
                                out.push_str(std::str::from_utf8(attr.key.as_ref()).unwrap_or(""));
                                out.push('=');
                                out.push('"');
                                out.push_str(std::str::from_utf8(&attr.value).unwrap_or(""));
                                out.push('"');
                            }
                            out.push_str(">\n");
                            depth += 1;
                        }
                        Ok(quick_xml::events::Event::Empty(e)) => {
                            out.push_str(&"  ".repeat(depth));
                            out.push('<');
                            out.push_str(std::str::from_utf8(e.name().as_ref()).unwrap_or(""));
                            for attr in e.attributes().flatten() {
                                out.push(' ');
                                out.push_str(std::str::from_utf8(attr.key.as_ref()).unwrap_or(""));
                                out.push('=');
                                out.push('"');
                                out.push_str(std::str::from_utf8(&attr.value).unwrap_or(""));
                                out.push('"');
                            }
                            out.push_str("/>\n");
                        }
                        Ok(quick_xml::events::Event::End(e)) => {
                            depth = depth.saturating_sub(1);
                            out.push_str(&"  ".repeat(depth));
                            out.push('<');
                            out.push('/');
                            out.push_str(std::str::from_utf8(e.name().as_ref()).unwrap_or(""));
                            out.push_str(">\n");
                        }
                        Ok(quick_xml::events::Event::Text(e)) => {
                            let raw = e
                                .decode()
                                .map_err(|e| ActionError::new(format!("invalid XML text: {e}")))?;
                            let t = quick_xml::escape::unescape(&raw)
                                .map_err(|e| ActionError::new(format!("invalid XML text: {e}")))?;
                            if !t.trim().is_empty() {
                                out.push_str(&"  ".repeat(depth));
                                out.push_str(&t);
                                out.push('\n');
                            }
                        }
                        Ok(quick_xml::events::Event::Decl(_)) => {
                            out.push_str("<?xml version=\"1.0\"?>\n");
                        }
                        Ok(quick_xml::events::Event::Eof) => break,
                        Ok(_) => {}
                        Err(e) => return err(format!("invalid XML: {e}")),
                    }
                    buf.clear();
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(
            SimpleAction::new(
                "xml-validate",
                "Validate XML",
                "Check that input is valid XML",
                "structured",
                &["xml", "validate"],
                |input, _| {
                    let mut reader = quick_xml::Reader::from_str(input);
                    let mut buf = Vec::new();
                    let mut stack: Vec<String> = Vec::new();
                    loop {
                        match reader.read_event_into(&mut buf) {
                            Ok(quick_xml::events::Event::Start(e)) => {
                                stack.push(String::from_utf8_lossy(e.name().as_ref()).into_owned())
                            }
                            Ok(quick_xml::events::Event::Empty(_)) => {}
                            Ok(quick_xml::events::Event::End(e)) => {
                                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                                if stack.pop().as_deref() != Some(name.as_str()) {
                                    return err("invalid XML: mismatched closing tag");
                                }
                            }
                            Ok(quick_xml::events::Event::Eof) => break,
                            Ok(_) => {}
                            Err(e) => return err(format!("invalid XML: {e}")),
                        }
                        buf.clear();
                    }
                    if !stack.is_empty() {
                        return err("invalid XML: unclosed tag");
                    }
                    Ok(ActionOutput::new(input).with_info("valid XML"))
                },
            )
            .kind(textbop_core::ActionKind::Validator),
        ),
        Box::new(SimpleAction::new(
            "jsonpath",
            "JSONPath Extract",
            "Extract values with a JSONPath expression",
            "structured",
            &["jsonpath", "extract"],
            |input, params| {
                let path = params
                    .get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ActionError::new("missing required parameter: path"))?;
                let v: serde_json::Value = serde_json::from_str(input)
                    .map_err(|e| ActionError::new(format!("invalid JSON: {e}")))?;
                let matches = jsonpath_lib::select(&v, path)
                    .map_err(|e| ActionError::new(format!("JSONPath error: {e}")))?;
                let mut out = String::new();
                for m in matches {
                    out.push_str(&m.to_string());
                    out.push('\n');
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "regex-extract",
            "Regex Extract",
            "Extract matches with a regex",
            "structured",
            &["regex", "extract"],
            |input, params| {
                let pattern = params
                    .get("pattern")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ActionError::new("missing required parameter: pattern"))?;
                let re = regex::Regex::new(pattern)
                    .map_err(|e| ActionError::new(format!("invalid regex: {e}")))?;
                let mut out = String::new();
                for m in re.find_iter(input) {
                    out.push_str(m.as_str());
                    out.push('\n');
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "regex-replace",
            "Regex Replace",
            "Replace matches with a regex",
            "structured",
            &["regex", "replace"],
            |input, params| {
                let pattern = params
                    .get("pattern")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ActionError::new("missing required parameter: pattern"))?;
                let replacement = params
                    .get("replacement")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let re = regex::Regex::new(pattern)
                    .map_err(|e| ActionError::new(format!("invalid regex: {e}")))?;
                Ok(ActionOutput::new(
                    re.replace_all(input, replacement).into_owned(),
                ))
            },
        )),
        Box::new(SimpleAction::new(
            "text-diff",
            "Text Diff",
            "Show a unified diff between two texts (param: other)",
            "structured",
            &["diff", "compare"],
            |input, params| {
                let other = params
                    .get("other")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ActionError::new("missing required parameter: other"))?;
                let mut out = String::new();
                for line in diff::lines(other, input) {
                    match line {
                        diff::Result::Left(l) => out.push_str(&format!("-{l}\n")),
                        diff::Result::Right(l) => out.push_str(&format!("+{l}\n")),
                        diff::Result::Both(_, l) => out.push_str(&format!(" {l}\n")),
                    }
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "byte-size",
            "Byte Size",
            "Convert bytes to human-readable size (param: bytes)",
            "structured",
            &["bytes", "size", "human"],
            |input, _| {
                let bytes: u64 = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid byte count"))?;
                let mut size = bytes as f64;
                let mut unit = "B";
                for u in ["B", "KiB", "MiB", "GiB", "TiB", "PiB"] {
                    if size < 1024.0 || u == "PiB" {
                        unit = u;
                        break;
                    }
                    size /= 1024.0;
                }
                Ok(ActionOutput::new(format!("{size:.2} {unit}")))
            },
        )),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, input: &str, params: serde_json::Value) -> Result<String, String> {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == id).unwrap();
        a.run(input, &params).map(|o| o.text).map_err(|e| e.message)
    }

    #[test]
    fn json_yaml_roundtrip() {
        let yaml = run(
            "json-to-yaml",
            "{\"a\":1,\"b\":[2,3]}",
            serde_json::json!({}),
        )
        .unwrap();
        let json = run("yaml-to-json", &yaml, serde_json::json!({})).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["a"], 1);
    }

    #[test]
    fn toml_validate_and_format() {
        assert!(run("toml-validate", "a = 1", serde_json::json!({})).is_ok());
        assert!(run("toml-validate", "a = ", serde_json::json!({})).is_err());
        let out = run("toml-format", "a=1\n[b]\nc=2", serde_json::json!({})).unwrap();
        assert!(out.contains("a = 1"));
    }

    #[test]
    fn csv_json_roundtrip() {
        let json = run(
            "csv-to-json",
            "name,age\nalice,30\nbob,25\n",
            serde_json::json!({}),
        )
        .unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v[0]["name"], "alice");
        let csv = run("json-to-csv", &json, serde_json::json!({})).unwrap();
        assert!(csv.contains("alice"));
    }

    #[test]
    fn xml_format_validates() {
        let out = run("xml-format", "<root><a>1</a></root>", serde_json::json!({})).unwrap();
        assert!(out.contains("<a>"));
        assert!(run("xml-validate", "<root><a>", serde_json::json!({})).is_err());
    }

    #[test]
    fn regex_extract_replace() {
        let out = run(
            "regex-extract",
            "a1b2c3",
            serde_json::json!({"pattern": "[0-9]"}),
        )
        .unwrap();
        assert_eq!(out, "1\n2\n3");
        let out = run(
            "regex-replace",
            "a1b2",
            serde_json::json!({"pattern": "[0-9]", "replacement": "X"}),
        )
        .unwrap();
        assert_eq!(out, "aXbX");
    }

    #[test]
    fn byte_size() {
        assert_eq!(
            run("byte-size", "1048576", serde_json::json!({})).unwrap(),
            "1.00 MiB"
        );
    }
}
