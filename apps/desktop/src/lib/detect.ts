export type Format = "json" | "yaml" | "xml" | "csv" | "markdown" | "text";

export type Language = "rust" | "python" | "go" | "bash" | "json" | "text";

// Only confident signals: a mis-guessed highlight on plain text is worse
// than no highlight, so weak/ambiguous content stays "text".
export function detectLanguage(text: string): Language {
  const t = text.trim();
  if (!t) return "text";
  if (/^#!.*\b(?:bash|sh)\b/.test(t)) return "bash";
  if ((t.startsWith("{") || t.startsWith("[")) && (() => { try { JSON.parse(t); return true; } catch { return false; } })()) return "json";
  if (/^\s*(?:pub\s+)?fn\s+\w+\s*\(/m.test(t) || /^\s*(?:pub\s+)?(?:struct|enum|impl|trait)\s+\w+/m.test(t) || /^\s*use\s+[\w:]+\s*;/m.test(t)
    || /^\s*let\s+(?:mut\s+)?\w+\s*[:=]/m.test(t) || /^\s*const\s+\w+\s*:/m.test(t) || /\bmatch\s+\w+\s*\{/m.test(t) || /\bif\s+let\s+/m.test(t)) return "rust";
  if (/^\s*package\s+\w+/m.test(t) || /^\s*func\s+\w+\s*\(/m.test(t)) return "go";
  if (/^\s*def\s+\w+\s*\(/m.test(t) || /^\s*(?:import|from\s+\w+\s+import)\s/m.test(t)
    || /^\s*print\s*\(/m.test(t) || /^\s*(?:for\s+\w+\s+in\s+.+|while\s+.+):/m.test(t)) return "python";
  if (/^\s*(?:[A-Za-z_]\w*=|export\s+\w+=)/m.test(t) && /^\s*(?:echo|cd|ls|mkdir|export|cargo|npm|git|sudo|apt|brew)\b/m.test(t)) return "bash";
  if (/^\s*(?:ls|cd|mkdir|rm|cp|mv|cat|grep|find|chmod|sudo|apt|brew|cargo|npm|git|docker)\s+[-$./\w]/m.test(t)) return "bash";
  return "text";
}

export function detectFormat(text: string): Format {
  const t = text.trim();
  if (!t) return "text";
  if (t.startsWith("{") || t.startsWith("[")) {
    try { JSON.parse(t); return "json"; } catch { /* fall through */ }
  }
  if (t.startsWith("<") && /<\/?[a-zA-Z][^>]*>/.test(t)) return "xml";
  if (/^#{1,6}\s/m.test(t) || /^\s*[-*]\s/m.test(t)) return "markdown";
  if (/^---[\s\S]*?---/.test(t) || /^[\w.-]+:\s/m.test(t)) return "yaml";
  if (/^[^\n]*,[^\n]*\n/.test(t) && !t.includes("\n\n")) return "csv";
  return "text";
}
