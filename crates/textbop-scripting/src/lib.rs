//! Boop-compatible sandboxed script runtime.
//!
//! Scripts are self-contained JS files with a JSON metadata comment at the top
//! and a top-level `main(state)` function. They run in QuickJS with no fs/net/
//! shell access, a memory limit and an interrupt-based timeout.

use serde::Deserialize;
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Debug, Clone, Deserialize)]
pub struct ScriptMeta {
    pub api: Option<u32>,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub bias: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ScriptOutput {
    pub text: Option<String>,
    pub info: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("missing metadata comment")]
    MissingMetadata,
    #[error("invalid metadata JSON: {0}")]
    BadMetadata(String),
    #[error("script error: {0}")]
    Js(String),
    #[error("script timed out")]
    Timeout,
    #[error("script memory limit exceeded")]
    MemoryLimit,
    #[error("script did not define main()")]
    NoMain,
}

/// Parse the leading `/** { ... } */` metadata comment.
pub fn parse_metadata(source: &str) -> Result<ScriptMeta, ScriptError> {
    let start = source.find("/**").ok_or(ScriptError::MissingMetadata)?;
    let end = source[start..]
        .find("**/")
        .map(|i| start + i)
        .ok_or(ScriptError::MissingMetadata)?;
    let body = &source[start + 3..end];
    let json: serde_json::Value =
        serde_json::from_str(body.trim()).map_err(|e| ScriptError::BadMetadata(e.to_string()))?;
    serde_json::from_value(json).map_err(|e| ScriptError::BadMetadata(e.to_string()))
}

const PRELUDE: &str = r#"
var __fullText = __fullTextInit;
var __selection = __selectionInit;
var __inserted = [];
var __info = [];
var __errors = [];
var __fullTextSet = false;
var __selectionSet = false;
var state = {
  get text() { return __selection !== null ? __selection : __fullText; },
  set text(v) { if (__selection !== null) { __selection = String(v); __selectionSet = true; } else { __fullText = String(v); __fullTextSet = true; } },
  get fullText() { return __fullText; },
  set fullText(v) { __fullText = String(v); __fullTextSet = true; },
  get selection() { return __selection === null ? '' : __selection; },
  set selection(v) { __selection = String(v); __selectionSet = true; },
  insert: function(s) { __inserted.push(String(s)); },
  postInfo: function(s) { __info.push(String(s)); },
  postError: function(s) { __errors.push(String(s)); }
};
"#;

fn map_err(msg: String) -> ScriptError {
    if msg.contains("interrupted") || msg.contains("interrupt") {
        ScriptError::Timeout
    } else if msg.contains("memory") || msg.contains("out of memory") {
        ScriptError::MemoryLimit
    } else {
        ScriptError::Js(msg)
    }
}

/// Run a script against `full_text` (with optional `selection`).
pub fn run_script(
    source: &str,
    full_text: &str,
    selection: Option<&str>,
    timeout: Duration,
    memory_limit: usize,
) -> Result<ScriptOutput, ScriptError> {
    let runtime = rquickjs::Runtime::new().map_err(|e| ScriptError::Js(e.to_string()))?;
    runtime.set_memory_limit(memory_limit);
    let deadline = Instant::now() + timeout;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let ctx = rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Js(e.to_string()))?;

    let full_json = serde_json::to_string(full_text).unwrap();
    let sel_json = match selection {
        Some(s) => serde_json::to_string(s).unwrap(),
        None => "null".to_string(),
    };
    let prelude = PRELUDE
        .replace("__fullTextInit", &full_json)
        .replace("__selectionInit", &sel_json);

    let wrapped = format!("{}\n{}\n", prelude, source);
    let out: serde_json::Value = ctx.with(|c| -> Result<serde_json::Value, ScriptError> {
        c.eval::<(), _>(wrapped).map_err(|e| map_err(e.to_string()))?;
        let has_main: bool = c.eval("typeof main === 'function'").unwrap_or(false);
        if !has_main { return Err(ScriptError::NoMain); }
        c.eval::<(), _>("main(state)").map_err(|e| map_err(e.to_string()))?;
        let s: String = c.eval(
            "JSON.stringify({ fullText: __fullText, fullTextSet: __fullTextSet, selection: __selection, selectionSet: __selectionSet, inserted: __inserted, info: __info, errors: __errors })",
        ).map_err(|e| ScriptError::Js(e.to_string()))?;
        Ok(serde_json::from_str(&s).unwrap_or(serde_json::json!({})))
    })?;
    let v = out;
    let info: Vec<String> = v["info"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let errors: Vec<String> = v["errors"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let inserted: Vec<String> = v["inserted"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let text = if !inserted.is_empty() {
        let inserted_text = inserted.join("");
        if let Some(sel) = selection {
            // replace selection with inserted text
            full_text.replacen(sel, &inserted_text, 1)
        } else {
            format!("{}{}", full_text, inserted_text)
        }
    } else if v["fullTextSet"].as_bool().unwrap_or(false) {
        v["fullText"].as_str().unwrap_or(full_text).to_string()
    } else if v["selectionSet"].as_bool().unwrap_or(false) {
        let sel = v["selection"].as_str().unwrap_or("");
        if let Some(orig) = selection {
            full_text.replacen(orig, sel, 1)
        } else {
            sel.to_string()
        }
    } else {
        full_text.to_string()
    };

    Ok(ScriptOutput {
        text: Some(text),
        info,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = r#"/**
  { "api":1, "name":"Upper", "description":"uppercases", "author":"t", "icon":"x", "tags":"a,b", "bias":0.5 }
**/
function main(state) { state.fullText = state.fullText.toUpperCase(); }
"#;

    #[test]
    fn parses_metadata() {
        let m = parse_metadata(SCRIPT).unwrap();
        assert_eq!(m.name, "Upper");
        assert_eq!(m.tags, "a,b");
        assert!((m.bias - 0.5).abs() < 1e-9);
    }

    #[test]
    fn runs_script() {
        let out = run_script(
            SCRIPT,
            "hello",
            None,
            Duration::from_secs(2),
            64 * 1024 * 1024,
        )
        .unwrap();
        assert_eq!(out.text.as_deref(), Some("HELLO"));
    }

    #[test]
    fn insert_replaces_selection() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.insert("X"); }"#;
        let out = run_script(
            src,
            "hello world",
            Some("world"),
            Duration::from_secs(2),
            64 * 1024 * 1024,
        )
        .unwrap();
        assert_eq!(out.text.as_deref(), Some("hello X"));
    }

    #[test]
    fn timeout_fires() {
        let src = r#"/** { "api":1, "name":"T" } **/
function main(state) { while(true){} }"#;
        let err =
            run_script(src, "x", None, Duration::from_millis(200), 64 * 1024 * 1024).unwrap_err();
        assert!(matches!(err, ScriptError::Timeout | ScriptError::Js(_)));
    }
}
