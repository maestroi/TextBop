import { describe, it, expect } from "vitest";
import { extractCommand } from "./command";

describe("extractCommand", () => {
  it("strips comments and blank lines", () => {
    expect(extractCommand("# install deps\n\nnpm install\n# done\n")).toBe("npm install");
  });
  it("joins multi-line commands with a space", () => {
    expect(extractCommand("npm\n  install\n  --save")).toBe("npm install --save");
  });
  it("returns empty string for comments only", () => {
    expect(extractCommand("# nothing\n# here")).toBe("");
  });
});
