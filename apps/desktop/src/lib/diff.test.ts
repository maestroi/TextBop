import { describe, it, expect } from "vitest";
import { diffLines } from "./diff";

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
