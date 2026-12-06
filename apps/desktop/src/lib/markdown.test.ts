import { describe, it, expect, beforeAll } from "vitest";
import { JSDOM } from "jsdom";

let renderMarkdown: (text: string) => string;

beforeAll(async () => {
  (globalThis as any).window = new JSDOM("").window;
  ({ renderMarkdown } = await import("./markdown"));
});

describe("renderMarkdown", () => {
  it("renders headings and emphasis", () => {
    const html = renderMarkdown("# Title\n\n**bold**");
    expect(html).toContain("<h1>");
    expect(html).toContain("<strong>bold</strong>");
  });

  it("strips script tags", () => {
    const html = renderMarkdown("<script>alert(1)</script>");
    expect(html).not.toContain("<script>");
  });

  it("strips event handlers", () => {
    const html = renderMarkdown('<img src=x onerror=alert(1)>');
    expect(html).not.toContain("onerror");
  });
});
