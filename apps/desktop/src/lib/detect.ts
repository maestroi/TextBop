export type Format = "json" | "yaml" | "xml" | "csv" | "markdown" | "text";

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
