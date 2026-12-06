import { marked } from "marked";
import DOMPurify from "dompurify";

// In the browser, dompurify is a ready instance; in node (tests) it is a factory.
const purify = (DOMPurify as any).sanitize
  ? DOMPurify
  : DOMPurify((globalThis as any).window);

export function renderMarkdown(text: string): string {
  return purify.sanitize(marked.parse(text, { async: false }) as string);
}
