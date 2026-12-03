//! Core transformation engine for TextBop.
//!
//! This crate has no dependency on Tauri, the frontend, the OS clipboard or
//! any graphical environment. The CLI and the desktop app both reuse it.

pub mod action;
pub mod registry;
pub mod search;

pub use action::{Action, ActionError, ActionKind, ActionOutput, ParamSpec, ParamType, Params};
pub use registry::Registry;
