import { describe, it, expect } from "vitest";
import { detectFormat } from "./detect";

describe("detectFormat", () => {
  it("json", () => expect(detectFormat('{"a":1}')).toBe("json"));
  it("xml", () => expect(detectFormat("<root><a/></root>")).toBe("xml"));
  it("yaml", () => expect(detectFormat("key: value\nfoo: bar")).toBe("yaml"));
  it("markdown", () => expect(detectFormat("# Title\n\nbody")).toBe("markdown"));
  it("text", () => expect(detectFormat("just some words")).toBe("text"));
});

describe("detectFormat markdown precedence", () => {
  it("markdown with a colon line is markdown, not yaml", () => {
    expect(detectFormat("# Title\n\nManual: download the tarball\n")).toBe("markdown");
  });
});
