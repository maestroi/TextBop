import { describe, it, expect, beforeEach } from "vitest";
import { loadSettings, saveSettings } from "./settings";

const store = new Map<string, string>();
const localStorageStub = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => { store.set(k, v); },
  removeItem: (k: string) => { store.delete(k); },
  clear: () => store.clear(),
};
(globalThis as any).localStorage = localStorageStub;

describe("settings", () => {
  beforeEach(() => store.clear());
  it("returns defaults when empty", () => {
    expect(loadSettings()).toEqual({ theme: "dark", fontSize: 14, autoRun: false, diffPreview: true });
  });
  it("round-trips", () => {
    saveSettings({ theme: "light", fontSize: 18, autoRun: true, diffPreview: false });
    expect(loadSettings()).toEqual({ theme: "light", fontSize: 18, autoRun: true, diffPreview: false });
  });
});
