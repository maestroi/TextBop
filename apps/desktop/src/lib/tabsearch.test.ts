import { describe, it, expect } from "vitest";
import { searchTabs } from "./tabsearch";

describe("searchTabs", () => {
  const tabs = [
    { id: "a", title: "A", text: "hello world\nfoo bar\n" },
    { id: "b", title: "B", text: "nothing here\nhello again" },
  ];
  it("finds matches across tabs with offsets", () => {
    const m = searchTabs(tabs, "hello");
    expect(m).toHaveLength(2);
    expect(m[0]).toMatchObject({ tabId: "a", line: 1, offset: 0, length: 5 });
    expect(m[1]).toMatchObject({ tabId: "b", line: 2, offset: 13 });
  });
  it("empty query returns nothing", () => expect(searchTabs(tabs, "  ")).toEqual([]));
  it("case-insensitive", () => expect(searchTabs(tabs, "HELLO")).toHaveLength(2));
});
