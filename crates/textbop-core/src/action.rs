use serde::{Deserialize, Serialize};
use std::fmt;

/// Parameters passed to an action (JSON object).
pub type Params = serde_json::Value;

/// Structured result of a transformation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActionOutput {
    /// The transformed text (or informational output for inspection actions).
    pub text: String,
    /// Optional non-blocking info message for the toolbar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info: Option<String>,
    /// Non-fatal warnings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

impl ActionOutput {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            info: None,
            warnings: vec![],
        }
    }
    pub fn with_info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }
    pub fn with_warning(mut self, warning: impl Into<String>) -> Self {
        self.warnings.push(warning.into());
        self
    }
}

/// Structured error returned by an action. Never panics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActionError {
    pub message: String,
}

impl ActionError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ActionError {}

/// Classification of an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionKind {
    /// Transforms the input text.
    Transform,
    /// Generates new content (no meaningful input).
    Generator,
    /// Validates input; must not replace the document.
    Validator,
    /// Inspects input and reports; must not replace the document.
    Inspector,
}

/// A single transformation or inspection action.
pub trait Action: Send + Sync {
    /// Stable identifier, e.g. "json-format".
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn category(&self) -> &'static str;
    fn tags(&self) -> &'static [&'static str];
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }
    /// Positive values rank higher in search results.
    fn bias(&self) -> f32 {
        0.0
    }
    /// Classification of the action.
    fn kind(&self) -> ActionKind {
        ActionKind::Transform
    }
    /// Typed parameter descriptors (empty = no params).
    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }
    /// Run the action. `input` is the text to transform (selection or full text).
    fn run(&self, input: &str, params: &Params) -> Result<ActionOutput, ActionError>;
}

/// Typed parameter descriptor for an action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParamSpec {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub ty: ParamType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default)]
    pub sensitive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ParamType {
    String,
    Multiline,
    Int,
    Decimal,
    Bool,
    Enum(Vec<String>),
}
