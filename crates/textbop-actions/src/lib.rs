//! Built-in transformations. Each action is a small struct wrapping a closure.

mod blockchain;
mod devops;
mod encoding;
mod generators;
mod hashing;
mod json;
mod structured;
mod text;
mod time;

use textbop_core::{Action, ActionError, ActionKind, ActionOutput, ParamSpec, Params};

type ActionFn = dyn Fn(&str, &Params) -> Result<ActionOutput, ActionError> + Send + Sync;

/// A simple closure-backed action.
pub struct SimpleAction {
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    cat: &'static str,
    tags: &'static [&'static str],
    aliases: &'static [&'static str],
    bias: f32,
    kind: ActionKind,
    params: Vec<ParamSpec>,
    f: Box<ActionFn>,
}

impl SimpleAction {
    pub fn new(
        id: &'static str,
        name: &'static str,
        desc: &'static str,
        cat: &'static str,
        tags: &'static [&'static str],
        f: impl Fn(&str, &Params) -> Result<ActionOutput, ActionError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            id,
            name,
            desc,
            cat,
            tags,
            aliases: &[],
            bias: 0.0,
            kind: ActionKind::Transform,
            params: Vec::new(),
            f: Box::new(f),
        }
    }
    pub fn aliases(mut self, aliases: &'static [&'static str]) -> Self {
        self.aliases = aliases;
        self
    }
    pub fn bias(mut self, bias: f32) -> Self {
        self.bias = bias;
        self
    }
    pub fn kind(mut self, kind: ActionKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn params(mut self, params: Vec<ParamSpec>) -> Self {
        self.params = params;
        self
    }
}

impl Action for SimpleAction {
    fn id(&self) -> &'static str {
        self.id
    }
    fn name(&self) -> &'static str {
        self.name
    }
    fn description(&self) -> &'static str {
        self.desc
    }
    fn category(&self) -> &'static str {
        self.cat
    }
    fn tags(&self) -> &'static [&'static str] {
        self.tags
    }
    fn aliases(&self) -> &'static [&'static str] {
        self.aliases
    }
    fn bias(&self) -> f32 {
        self.bias
    }
    fn kind(&self) -> ActionKind {
        self.kind
    }
    fn params(&self) -> Vec<ParamSpec> {
        self.params.clone()
    }
    fn run(&self, input: &str, params: &Params) -> Result<ActionOutput, ActionError> {
        (self.f)(input, params)
    }
}

/// All built-in actions.
pub fn all_actions() -> Vec<Box<dyn Action>> {
    let mut v: Vec<Box<dyn Action>> = Vec::new();
    v.extend(json::actions());
    v.extend(encoding::actions());
    v.extend(text::actions());
    v.extend(hashing::actions());
    v.extend(generators::actions());
    v.extend(time::actions());
    v.extend(structured::actions());
    v.extend(devops::actions());
    v.extend(blockchain::actions());
    v
}

/// Helper: parse a JSON object param.
pub fn param_str<'a>(params: &'a Params, key: &str) -> Option<&'a str> {
    params.get(key).and_then(|v| v.as_str())
}

pub fn param_f64(params: &Params, key: &str) -> Option<f64> {
    params.get(key).and_then(|v| v.as_f64())
}

pub fn param_usize(params: &Params, key: &str) -> Option<usize> {
    params.get(key).and_then(|v| v.as_u64()).map(|n| n as usize)
}
