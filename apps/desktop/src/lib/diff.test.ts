import { describe, it, expect } from "vitest";
import { canPreviewDiff, diffLines, MAX_DIFF_LINES } from "./diff";

describe("diffLines", () => {
  it("identical", () => {
    expect(diffLines("a\nb", "a\nb").every((l) => l.type === "same")).toBe(true);
  });
  it("added line", () => {
    const d = diffLines("a", "a\nb");
    expect(d.some((l) => l.type === "add" && l.text === "b")).toBe(true);
  });
  it("removed line", () => {
    const d = diffLines("a\nb", "a");
    expect(d.some((l) => l.type === "del" && l.text === "b")).toBe(true);
  });
});

describe("canPreviewDiff", () => {
  it("allows small documents", () => {
    expect(canPreviewDiff("a\nb", "a\nc")).toBe(true);
  });
  it("refuses documents over the line cap", () => {
    const big = "x\n".repeat(MAX_DIFF_LINES); // MAX_DIFF_LINES + 1 lines by split
    expect(canPreviewDiff(big, "small")).toBe(false);
    expect(canPreviewDiff("small", big)).toBe(false);
  });
});
