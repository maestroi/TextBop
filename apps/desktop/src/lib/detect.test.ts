import { describe, it, expect } from "vitest";
import { detectFormat, detectLanguage } from "./detect";

describe("detectFormat", () => {
  it("json", () => expect(detectFormat('{"a":1}')).toBe("json"));
  it("xml", () => expect(detectFormat("<root><a/></root>")).toBe("xml"));
  it("yaml", () => expect(detectFormat("key: value\nfoo: bar")).toBe("yaml"));
  it("markdown", () => expect(detectFormat("# Title\n\nbody")).toBe("markdown"));
  it("text", () => expect(detectFormat("just some words")).toBe("text"));
});

describe("detectLanguage", () => {
  it("rust", () => expect(detectLanguage("fn main() {\n    let mut x = 1;\n}")).toBe("rust"));
  it("go", () => expect(detectLanguage("package main\n\nfunc main() {}\n")).toBe("go"));
  it("python", () => expect(detectLanguage("import os\n\ndef main():\n    pass\n")).toBe("python"));
  it("bash shebang", () => expect(detectLanguage("#!/bin/bash\necho hello\n")).toBe("bash"));
  it("bash via variables and commands", () => expect(detectLanguage("NAME=world\necho $NAME\n")).toBe("bash"));
  it("json", () => expect(detectLanguage('{"a": 1}')).toBe("json"));
  it("plain prose stays text", () => expect(detectLanguage("just some words about fn and package")).toBe("text"));
  it("rust snippet without fn", () => expect(detectLanguage("let mut x = 1;\nx += 2;")).toBe("rust"));
  it("go snippet without package", () => expect(detectLanguage("func main() {\n\tprintln(\"hi\")\n}")).toBe("go"));
  it("python snippet without def/import", () => expect(detectLanguage("print(\"hi\")\nfor i in range(3):\n    print(i)\n")).toBe("python"));
  it("bash commands only", () => expect(detectLanguage("ls -la\ngrep -r foo .\n")).toBe("bash"));
  it("bash script with shebang, assignment and echo", () => expect(detectLanguage('#!/bin/bash\nprovider="Hostinger"\necho \'The best hosting provider is $provider\'\necho "The best hosting provider is $provider"\n')).toBe("bash"));
});

describe("detectFormat markdown precedence", () => {
  it("markdown with a colon line is markdown, not yaml", () => {
    expect(detectFormat("# Title\n\nManual: download the tarball\n")).toBe("markdown");
  });
});
