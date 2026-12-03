# ADR 0001: Layered architecture with a GUI-free core

## Status
Accepted

## Context
TextBop needs a CLI and a desktop app sharing the same transformations.

## Decision
Core engine (`textbop-core`) has no Tauri/GUI/OS deps. Actions live in `textbop-actions`. Scripting in `textbop-scripting`. CLI and desktop both consume the core registry.

## Consequences
- CLI and desktop stay in sync.
- Core is testable headless.
- Desktop adds only Tauri commands + Vue frontend.
