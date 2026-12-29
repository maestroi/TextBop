// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { mount } from "@vue/test-utils";
import Editor from "./Editor.vue";
import { language } from "@codemirror/language";

// CodeMirror locates lines from element rects; jsdom reports all zeros.
// Give lines/gutters real 20px tops *before* mount so the height map is sane.
function installRectStubs() {
  const original = HTMLElement.prototype.getBoundingClientRect;
  const originalRangeRects = Range.prototype.getClientRects;
  Range.prototype.getClientRects = () => [] as unknown as DOMRectList;
  HTMLElement.prototype.getBoundingClientRect = function () {
    let top = 0;
    if (this.classList.contains("cm-line") && this.parentElement) {
      top = Array.from(this.parentElement.children).indexOf(this) * 20;
    } else if (this.classList.contains("cm-gutterElement") && /^\d+$/.test(this.textContent ?? "")) {
      top = (Number(this.textContent) - 1) * 20;
    }
    return {
      top, bottom: top + 20, left: 0, right: 200, width: 200, height: 20, x: 0, y: top,
      toJSON: () => ({}),
    } as DOMRect;
  };
  return () => {
    HTMLElement.prototype.getBoundingClientRect = original;
    Range.prototype.getClientRects = originalRangeRects;
  };
}

function gutter(w: ReturnType<typeof mount>, lineNo: number) {
  const el = w.findAll(".cm-lineNumbers .cm-gutterElement").find((g) => g.text() === String(lineNo));
  expect(el, `gutter for line ${lineNo}`).toBeTruthy();
  return el!;
}

describe("language detection", () => {
  function langName(w: ReturnType<typeof mount>): string | null {
    const vm = w.vm as unknown as { getView: () => { state: { facet: (f: unknown) => { name?: string } | null } } };
    return vm.getView().state.facet(language)?.name ?? null;
  }

  it("picks Rust for main.rs-like content on open", async () => {
    const restore = installRectStubs();
    const w = mount(Editor, { props: { value: "use anyhow::{Context, Result};\nfn main() {}\n", fontSize: 14, dark: true, wrap: false } });
    expect(langName(w)).toBe("rust");
    await new Promise((r) => setTimeout(r, 20));
    restore();
  });

  it("switches to Rust when main.rs-like code is pasted into a plain tab", async () => {
    const restore = installRectStubs();
    const w = mount(Editor, { props: { value: "hello", fontSize: 14, dark: true, wrap: false } });
    expect(langName(w)).toBeNull();
    const vm = w.vm as unknown as { getView: () => { dispatch: (t: unknown) => void } };
    vm.getView().dispatch({ changes: { from: 0, to: 5, insert: "use anyhow::{Context, Result};\nfn main() {}\n" } });
    expect(langName(w)).toBe("rust");
    await new Promise((r) => setTimeout(r, 20));
    restore();
  });
});

describe("find", () => {
  it("openFind shows the search panel", async () => {
    const restore = installRectStubs();
    const w = mount(Editor, { props: { value: "hello", fontSize: 14, dark: true, wrap: false } });
    const vm = w.vm as unknown as { openFind: () => void };
    vm.openFind();
    expect(w.find(".cm-panel.cm-search").exists()).toBe(true);
    await new Promise((r) => setTimeout(r, 20));
    restore();
  });
});

describe("line-number gutter selection", () => {
  it("clicking a line number selects the whole line", async () => {
    const restore = installRectStubs();
    const w = mount(Editor, { props: { value: "alpha\nbeta\ngamma", fontSize: 14, dark: true, wrap: false } });
    await gutter(w, 2).trigger("mousedown");
    restore();
    expect((w.vm as unknown as { getSelection: () => string | null }).getSelection()).toBe("beta");
  });

  it("dragging over line numbers selects the full range of lines", async () => {
    const restore = installRectStubs();
    const w = mount(Editor, { props: { value: "alpha\nbeta\ngamma", fontSize: 14, dark: true, wrap: false } });
    await gutter(w, 2).trigger("mousedown");
    await gutter(w, 3).trigger("mouseover");
    window.dispatchEvent(new MouseEvent("mouseup"));
    restore();
    expect((w.vm as unknown as { getSelection: () => string | null }).getSelection()).toBe("beta\ngamma");
  });
});
