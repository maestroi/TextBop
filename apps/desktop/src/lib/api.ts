import { invoke } from "@tauri-apps/api/core";

export interface ParamSpec {
  name: string;
  label: string;
  description: string;
  ty: "String" | "Multiline" | "Int" | "Decimal" | "Bool" | { Enum: string[] };
  default?: unknown;
  required?: boolean;
  min?: number;
  max?: number;
  sensitive?: boolean;
}

export interface ActionInfo {
  id: string;
  name: string;
  description: string;
  category: string;
  tags: string[];
  aliases: string[];
  bias: number;
  kind: string;
  params: ParamSpec[];
}

export interface ActionResult {
  text: string;
  info: string | null;
  warnings: string[];
  kind: string;
}

export interface ScriptResult {
  text: string | null;
  info: string[];
  errors: string[];
}

export async function listActions(): Promise<ActionInfo[]> {
  return invoke<ActionInfo[]>("list_actions");
}

export async function searchActions(query: string, limit = 20): Promise<ActionInfo[]> {
  return invoke<ActionInfo[]>("search_actions", { query, limit });
}

export async function runAction(id: string, input: string, params: Record<string, unknown> = {}): Promise<ActionResult> {
  return invoke<ActionResult>("run_action", { id, input, params });
}

export interface Snippet { id: string; name: string; text: string; created_at: number; }

export async function listSnippets(): Promise<Snippet[]> {
  return invoke<Snippet[]>("list_snippets");
}

export async function addSnippet(name: string, text: string): Promise<Snippet> {
  return invoke<Snippet>("add_snippet", { name, text });
}

export async function deleteSnippet(id: string): Promise<void> {
  return invoke<void>("delete_snippet", { id });
}

export async function runScript(
  source: string,
  fullText: string,
  selectionStart: number | null,
  selectionEnd: number | null,
  caret: number | null,
): Promise<ScriptResult> {
  return invoke<ScriptResult>("run_script", { source, fullText, selectionStart, selectionEnd, caret });
}
