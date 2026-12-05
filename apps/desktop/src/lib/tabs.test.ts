import { describe, it, expect, beforeEach } from "vitest";
import { loadTabs, loadActiveTabId, saveTabs, clearTabs } from "./tabs";

const store = new Map<string, string>();
(globalThis as any).localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => { store.set(k, v); },
  removeItem: (k: string) => { store.delete(k); },
  clear: () => store.clear(),
};

describe("tabs", () => {
  beforeEach(() => store.clear());
  it("returns null when empty", () => {
    expect(loadTabs()).toBeNull();
    expect(loadActiveTabId()).toBeNull();
  });
  it("round-trips tabs and active id", () => {
    const tabs = [{ id: "t1", title: "A", text: "hi", revision: 2 }];
    saveTabs(tabs, "t1");
    expect(loadTabs()).toEqual(tabs);
    expect(loadActiveTabId()).toBe("t1");
  });
  it("drops malformed entries", () => {
    store.set("textbop.tabs", JSON.stringify([{ id: "t1", title: "A", text: "x", revision: 1 }, { bad: true }]));
    expect(loadTabs()).toEqual([{ id: "t1", title: "A", text: "x", revision: 1 }]);
  });
  it("clearTabs removes both keys", () => {
    saveTabs([{ id: "t1", title: "A", text: "", revision: 0 }], "t1");
    clearTabs();
    expect(loadTabs()).toBeNull();
    expect(loadActiveTabId()).toBeNull();
  });
});
