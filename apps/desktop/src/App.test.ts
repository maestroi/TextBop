// @vitest-environment jsdom
import { describe, expect, it, vi, beforeEach } from "vitest";
import { mount } from "@vue/test-utils";
import { nextTick } from "vue";
import { check } from "@tauri-apps/plugin-updater";

// App.vue talks to Tauri and the Rust backend; stub both so the shell
// component can mount in a plain jsdom environment.
vi.mock("@tauri-apps/plugin-updater", () => ({ check: vi.fn(async () => null) }));
vi.mock("@tauri-apps/plugin-process", () => ({ relaunch: vi.fn() }));
vi.mock("@tauri-apps/api/app", () => ({ getVersion: vi.fn(async () => "0.0.0") }));
vi.mock("./lib/api", () => ({
  listActions: vi.fn(async () => []),
  runAction: vi.fn(),
  listSnippets: vi.fn(async () => []),
  addSnippet: vi.fn(),
  deleteSnippet: vi.fn(),
}));
vi.mock("./components/Editor.vue", () => ({
  default: {
    name: "Editor",
    template: '<div class="editor-stub" />',
    // App.vue's template reads these off the editor ref while rendering.
    methods: {
      getDoc: () => ({ length: 0, slice: () => "" }),
      getSelectionRange: () => null,
      getCaret: () => 0,
      getSelection: () => null,
      canUndo: () => false,
      canRedo: () => false,
    },
  },
}));

import App from "./App.vue";

beforeEach(() => localStorage.clear());

describe("App shell", () => {
  it("renames a tab via double-click and Enter, persisted to localStorage", async () => {
    const w = mount(App);
    await w.find(".tab-title").trigger("dblclick");
    const input = w.find("input.tab-rename");
    expect(input.exists()).toBe(true);
    await input.setValue("Renamed");
    await input.trigger("keydown", { key: "Enter" });
    expect(w.find(".tab-title").text()).toBe("Renamed");
    await nextTick();
    expect(localStorage.getItem("textbop.tabs")).toContain("Renamed");
  });

  it("cancels rename with Escape and keeps the old title", async () => {
    const w = mount(App);
    await w.find(".tab-title").trigger("dblclick");
    await w.find("input.tab-rename").setValue("Nope");
    await w.find("input.tab-rename").trigger("keydown", { key: "Escape" });
    expect(w.find("input.tab-rename").exists()).toBe(false);
    expect(w.find(".tab-title").text()).toBe("Scratch");
  });

  it("F2 starts renaming the active tab", async () => {
    const w = mount(App);
    // onMounted wires the window keydown listener after an await; flush it.
    await nextTick();
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "F2" }));
    await nextTick();
    expect(w.find("input.tab-rename").exists()).toBe(true);
  });

  it("shows release notes in the update prompt", async () => {
    vi.mocked(check).mockResolvedValueOnce({
      version: "9.9.9",
      notes: "* First thing\n* Second thing",
      date: "2026-12-12",
      downloadAndInstall: vi.fn(async () => {}),
    } as unknown as NonNullable<Awaited<ReturnType<typeof check>>>);
    const w = mount(App);
    // onMounted awaits listActions() before kicking off the update check.
    await vi.waitFor(() => expect(w.find(".update-modal").exists()).toBe(true));
    expect(w.find(".update-notes").text()).toContain("First thing");
    expect(w.find(".update-notes").text()).toContain("Second thing");
  });

  it("restores a closed tab from the tab bar", async () => {
    const w = mount(App);
    await w.find(".tab-add").trigger("click");
    expect(w.findAll(".tab")).toHaveLength(2);
    await w.findAll(".tab-close")[1].trigger("click");
    expect(w.findAll(".tab")).toHaveLength(1);
    const restore = w.find(".tab-restore");
    expect(restore.exists()).toBe(true);
    expect(restore.text()).toContain("Tab 2");
    await restore.trigger("click");
    expect(w.findAll(".tab")).toHaveLength(2);
    expect(w.find(".tab.active .tab-title").text()).toBe("Tab 2");
    expect(w.find(".tab-restore").exists()).toBe(false);
  });

  it("Ctrl+T adds a tab and Ctrl+Shift+Tab steps back to the previous one", async () => {
    const w = mount(App);
    await new Promise((r) => setTimeout(r, 0)); // listener registers after the awaited listActions()
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "t", ctrlKey: true }));
    await nextTick();
    expect(w.findAll(".tab")).toHaveLength(2);
    expect(w.find(".tab.active .tab-title").text()).toBe("Tab 2");
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", ctrlKey: true, shiftKey: true }));
    await nextTick();
    expect(w.find(".tab.active .tab-title").text()).toBe("Scratch");
  });

  it("Ctrl+D duplicates the active tab", async () => {
    const w = mount(App);
    await new Promise((r) => setTimeout(r, 0)); // listener registers after the awaited listActions()
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "d", ctrlKey: true }));
    await nextTick();
    expect(w.findAll(".tab")).toHaveLength(2);
    expect(w.find(".tab.active .tab-title").text()).toBe("Scratch copy");
  });

  it("gear opens settings, search button opens the palette", async () => {
    const w = mount(App);
    await w.find('button[title^="Settings"]').trigger("click");
    expect(w.find(".settings-panel").exists()).toBe(true);
    await w.find(".settings-panel .btn-close").trigger("click");
    expect(w.find(".settings-panel").exists()).toBe(false);
    await w.find(".search-btn").trigger("click");
    expect(w.find(".palette-overlay").exists()).toBe(true);
  });
});