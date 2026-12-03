import { describe, it, expect } from "vitest";
import { utf16ToUtf8Offset, utf8ToUtf16Offset, isStale, type TransformSnapshot } from "./transform";

describe("utf16/utf8 offset conversion", () => {
  it("handles ASCII", () => {
    expect(utf16ToUtf8Offset("hello", 3)).toBe(3);
    expect(utf8ToUtf16Offset("hello", 3)).toBe(3);
  });
  it("handles emoji (surrogate pairs)", () => {
    const doc = "a🎉b";
    // UTF-16: a=0, 🎉=1..2, b=3
    expect(utf16ToUtf8Offset(doc, 1)).toBe(1);
    expect(utf16ToUtf8Offset(doc, 3)).toBe(5);
    expect(utf8ToUtf16Offset(doc, 1)).toBe(1);
    expect(utf8ToUtf16Offset(doc, 5)).toBe(3);
  });
  it("handles multi-byte non-emoji", () => {
    const doc = "héllo";
    expect(utf16ToUtf8Offset(doc, 2)).toBe(3);
    expect(utf8ToUtf16Offset(doc, 3)).toBe(2);
  });
});

describe("isStale", () => {
  const snap: TransformSnapshot = { requestId: 1, actionId: "x", docRevision: 5, input: "", selection: null, caret: 0 };
  it("detects revision change", () => {
    expect(isStale(snap, 5)).toBe(false);
    expect(isStale(snap, 6)).toBe(true);
  });
});
