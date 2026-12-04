//! Boop-compatible sandboxed script runtime.
//!
//! Scripts are self-contained JS files with a JSON metadata comment at the top
//! and a top-level `main(state)` function. They run in QuickJS with no fs/net/
//! shell access, a memory limit and an interrupt-based timeout.
//!
//! Edit model (Boop semantics):
//! - `state.fullText = v` replaces the whole document.
//! - `state.selection = v` replaces the current selection range.
//! - `state.text = v` replaces the selection if one exists, otherwise the document.
//! - `state.insert(s)` replaces the selection with `s`, or inserts at the caret
//!   when there is no selection. Multiple inserts are concatenated and applied once.
//! - `state.postInfo(s)` / `state.postError(s)` collect non-fatal messages.
//!
//! User data is passed through runtime value bindings, never interpolated into
//! executable JavaScript.

use serde::Deserialize;
use std::time::{Duration, Instant};
use thiserror::Error;

/// Maximum accepted output size (bytes).
pub const MAX_OUTPUT_BYTES: usize = 10 * 1024 * 1024;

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
    #[error("script output too large")]
    OutputTooLarge,
}

/// Explicit, validated input ranges for a script run.
#[derive(Debug, Clone)]
pub struct ScriptInput<'a> {
    pub full_text: &'a str,
    /// Byte offsets of the selection, if any.
    pub selection: Option<(usize, usize)>,
    /// Byte offset of the caret.
    pub caret: usize,
}

impl<'a> ScriptInput<'a> {
    pub fn new(full_text: &'a str) -> Self {
        Self {
            full_text,
            selection: None,
            caret: full_text.len(),
        }
    }

    /// Validate ranges against the document. Returns an error string on failure.
    pub fn validate(&self) -> Result<(), String> {
        let len = self.full_text.len();
        if self.caret > len {
            return Err(format!(
                "caret offset {caret} out of range (len {len})",
                caret = self.caret
            ));
        }
        if !self.full_text.is_char_boundary(self.caret) {
            return Err("caret offset is not a char boundary".to_string());
        }
        if let Some((s, e)) = self.selection {
            if s > e || e > len {
                return Err(format!(
                    "selection range ({s}, {e}) out of range (len {len})"
                ));
            }
            if !self.full_text.is_char_boundary(s) || !self.full_text.is_char_boundary(e) {
                return Err("selection offsets are not char boundaries".to_string());
            }
        }
        Ok(())
    }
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
var __caret = __caretInit;
var __inserted = [];
var __info = [];
var __errors = [];
var __fullTextSet = false;
var __selectionSet = false;
var state = {
  get text() { return __selection == null ? __fullText : __selection; },
  set text(v) { if (__selection == null) { __fullText = String(v); __fullTextSet = true; } else { __selection = String(v); __selectionSet = true; } },
  get fullText() { return __fullText; },
  set fullText(v) { __fullText = String(v); __fullTextSet = true; },
  get selection() { return __selection == null ? '' : __selection; },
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

/// Run a script against `input`.
pub fn run_script(
    source: &str,
    input: &ScriptInput,
    timeout: Duration,
    memory_limit: usize,
) -> Result<ScriptOutput, ScriptError> {
    input.validate().map_err(ScriptError::Js)?;

    let runtime = rquickjs::Runtime::new().map_err(|e| ScriptError::Js(e.to_string()))?;
    runtime.set_memory_limit(memory_limit);
    let deadline = Instant::now() + timeout;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let ctx = rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Js(e.to_string()))?;

    let selection_text = input.selection.map(|(s, e)| &input.full_text[s..e]);

    let out: serde_json::Value = ctx.with(|c| -> Result<serde_json::Value, ScriptError> {
        let globals = c.globals();
        globals
            .set("__fullTextInit", input.full_text)
            .map_err(|e| ScriptError::Js(e.to_string()))?;
        globals
            .set("__selectionInit", selection_text)
            .map_err(|e| ScriptError::Js(e.to_string()))?;
        globals
            .set("__caretInit", input.caret)
            .map_err(|e| ScriptError::Js(e.to_string()))?;

        let wrapped = format!("{}\n{}\n", PRELUDE, source);
        c.eval::<(), _>(wrapped).map_err(|e| map_err(e.to_string()))?;
        let has_main: bool = c.eval("typeof main === 'function'").unwrap_or(false);
        if !has_main {
            return Err(ScriptError::NoMain);
        }
        c.eval::<(), _>("main(state)").map_err(|e| map_err(e.to_string()))?;
        let s: String = c
            .eval(
                "JSON.stringify({ fullText: __fullText, fullTextSet: __fullTextSet, selection: __selection, selectionSet: __selectionSet, inserted: __inserted, info: __info, errors: __errors })",
            )
            .map_err(|e| ScriptError::Js(e.to_string()))?;
        Ok(serde_json::from_str(&s).unwrap_or(serde_json::json!({})))
    })?;

    let info: Vec<String> = out["info"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let errors: Vec<String> = out["errors"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let inserted: Vec<String> = out["inserted"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let full = input.full_text;
    let text = if !inserted.is_empty() {
        let inserted_text = inserted.join("");
        match input.selection {
            Some((s, e)) => format!("{}{}{}", &full[..s], inserted_text, &full[e..]),
            None => {
                let caret = input.caret.min(full.len());
                format!("{}{}{}", &full[..caret], inserted_text, &full[caret..])
            }
        }
    } else if out["fullTextSet"].as_bool().unwrap_or(false) {
        out["fullText"].as_str().unwrap_or(full).to_string()
    } else if out["selectionSet"].as_bool().unwrap_or(false) {
        let sel = out["selection"].as_str().unwrap_or("");
        match input.selection {
            Some((s, e)) => format!("{}{}{}", &full[..s], sel, &full[e..]),
            None => sel.to_string(),
        }
    } else {
        full.to_string()
    };

    if text.len() > MAX_OUTPUT_BYTES {
        return Err(ScriptError::OutputTooLarge);
    }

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

    fn run(src: &str, input: &ScriptInput) -> Result<ScriptOutput, ScriptError> {
        run_script(src, input, Duration::from_secs(2), 64 * 1024 * 1024)
    }

    #[test]
    fn parses_metadata() {
        let m = parse_metadata(SCRIPT).unwrap();
        assert_eq!(m.name, "Upper");
        assert_eq!(m.tags, "a,b");
        assert!((m.bias - 0.5).abs() < 1e-9);
    }

    #[test]
    fn runs_script() {
        let out = run(SCRIPT, &ScriptInput::new("hello")).unwrap();
        assert_eq!(out.text.as_deref(), Some("HELLO"));
    }

    #[test]
    fn insert_replaces_selection() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.insert("X"); }"#;
        let input = ScriptInput {
            full_text: "hello world",
            selection: Some((6, 11)),
            caret: 11,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("hello X"));
    }

    #[test]
    fn insert_at_caret_without_selection() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.insert("X"); }"#;
        let input = ScriptInput {
            full_text: "hello world",
            selection: None,
            caret: 5,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("helloX world"));
    }

    #[test]
    fn identical_text_multiple_times_replaces_only_selection() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.selection = "X"; }"#;
        let input = ScriptInput {
            full_text: "foo bar foo",
            selection: Some((8, 11)),
            caret: 11,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("foo bar X"));
    }

    #[test]
    fn selection_at_beginning_middle_end() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.selection = "X"; }"#;
        for (s, e, expected) in [
            (0, 3, "X bar baz"),
            (4, 7, "foo X baz"),
            (8, 11, "foo bar X"),
        ] {
            let input = ScriptInput {
                full_text: "foo bar baz",
                selection: Some((s, e)),
                caret: e,
            };
            let out = run(src, &input).unwrap();
            assert_eq!(out.text.as_deref(), Some(expected));
        }
    }

    #[test]
    fn empty_selection_inserts_at_caret() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.insert("X"); }"#;
        let input = ScriptInput {
            full_text: "hello",
            selection: Some((2, 2)),
            caret: 2,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("heXllo"));
    }

    #[test]
    fn multiple_insertions_concatenate() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.insert("a"); state.insert("b"); }"#;
        let input = ScriptInput {
            full_text: "hello",
            selection: Some((2, 3)),
            caret: 3,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("heablo"));
    }

    #[test]
    fn emoji_and_unicode() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.selection = "🎉"; }"#;
        let input = ScriptInput {
            full_text: "a🎉b",
            selection: Some((1, 5)),
            caret: 5,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("a🎉b"));
    }

    #[test]
    fn input_with_quotes_and_js_syntax_is_safe() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.fullText = state.fullText + "!"; }"#;
        let input = ScriptInput::new("\"; alert(1); //");
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("\"; alert(1); //!"));
    }

    #[test]
    fn input_with_runtime_placeholder_strings_is_safe() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) { state.fullText = state.fullText; }"#;
        let input = ScriptInput::new("__fullTextInit __selectionInit __caretInit");
        let out = run(src, &input).unwrap();
        assert_eq!(
            out.text.as_deref(),
            Some("__fullTextInit __selectionInit __caretInit")
        );
    }

    #[test]
    fn script_error_does_not_modify_editor() {
        let src = r#"/** { "api":1, "name":"E" } **/
function main(state) { state.fullText = "changed"; throw new Error("boom"); }"#;
        let err = run(src, &ScriptInput::new("original")).unwrap_err();
        assert!(matches!(err, ScriptError::Js(_)));
    }

    #[test]
    fn timeout_fires() {
        let src = r#"/** { "api":1, "name":"T" } **/
function main(state) { while(true){} }"#;
        let err = run_script(
            src,
            &ScriptInput::new("x"),
            Duration::from_millis(200),
            64 * 1024 * 1024,
        )
        .unwrap_err();
        assert!(matches!(err, ScriptError::Timeout | ScriptError::Js(_)));
    }

    #[test]
    fn missing_main_is_error() {
        let src = r#"/** { "api":1, "name":"N" } **/
function notMain() {}"#;
        let err = run(src, &ScriptInput::new("x")).unwrap_err();
        assert!(matches!(err, ScriptError::NoMain));
    }

    #[test]
    fn malformed_metadata_is_error() {
        let err = parse_metadata("/** not json **/").unwrap_err();
        assert!(matches!(err, ScriptError::BadMetadata(_)));
    }

    #[test]
    fn missing_metadata_is_error() {
        let err = parse_metadata("function main() {}").unwrap_err();
        assert!(matches!(err, ScriptError::MissingMetadata));
    }

    #[test]
    fn invalid_selection_range_is_error() {
        let src = r#"/** { "api":1, "name":"I" } **/
function main(state) {}"#;
        let input = ScriptInput {
            full_text: "hello",
            selection: Some((3, 10)),
            caret: 3,
        };
        let err = run(src, &input).unwrap_err();
        assert!(matches!(err, ScriptError::Js(_)));
    }

    #[test]
    fn output_too_large_is_error() {
        let src = r#"/** { "api":1, "name":"L" } **/
function main(state) { state.fullText = "x".repeat(11 * 1024 * 1024); }"#;
        let err = run(src, &ScriptInput::new("x")).unwrap_err();
        assert!(matches!(err, ScriptError::OutputTooLarge));
    }
}

#[cfg(test)]
mod help_example_tests {
    use super::*;

    fn run(src: &str, input: &ScriptInput) -> Result<ScriptOutput, ScriptError> {
        run_script(src, input, Duration::from_secs(2), 64 * 1024 * 1024)
    }

    #[test]
    fn example_uppercase_selection() {
        let src = "function main(state) { state.text = state.selection.toUpperCase(); }";
        let input = ScriptInput {
            full_text: "hello world",
            selection: Some((0, 5)),
            caret: 5,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("HELLO world"));
    }

    #[test]
    fn example_reverse_lines() {
        let src = "function main(state) { state.fullText = state.fullText.split(\"\\n\").reverse().join(\"\\n\"); }";
        let out = run(src, &ScriptInput::new("a\nb\nc")).unwrap();
        assert_eq!(out.text.as_deref(), Some("c\nb\na"));
    }

    #[test]
    fn example_insert_at_caret() {
        let src = "function main(state) { state.insert(\"// TODO\\n\"); }";
        let input = ScriptInput {
            full_text: "hello",
            selection: None,
            caret: 5,
        };
        let out = run(src, &input).unwrap();
        assert_eq!(out.text.as_deref(), Some("hello// TODO\n"));
    }

    #[test]
    fn example_json_pretty_print() {
        let src = "function main(state) { state.text = JSON.stringify(JSON.parse(state.text), null, 2); }";
        let out = run(src, &ScriptInput::new("{\"a\":1}")).unwrap();
        assert_eq!(out.text.as_deref(), Some("{\n  \"a\": 1\n}"));
    }
}
