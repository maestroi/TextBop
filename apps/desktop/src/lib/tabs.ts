export interface SavedTab { id: string; title: string; text: string; revision: number; }

const KEY = "textbop.tabs";
const ACTIVE_KEY = "textbop.activeTab";

export function loadTabs(): SavedTab[] | null {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return null;
    const arr = JSON.parse(raw);
    if (!Array.isArray(arr) || arr.length === 0) return null;
    const tabs = arr.filter((t) => t && typeof t.id === "string" && typeof t.title === "string" && typeof t.text === "string" && typeof t.revision === "number");
    return tabs.length ? tabs : null;
  } catch { return null; }
}

export function loadActiveTabId(): string | null {
  try { return localStorage.getItem(ACTIVE_KEY); } catch { return null; }
}

export function saveTabs(tabs: SavedTab[], activeId: string): void {
  localStorage.setItem(KEY, JSON.stringify(tabs));
  localStorage.setItem(ACTIVE_KEY, activeId);
}

export function clearTabs(): void {
  localStorage.removeItem(KEY);
  localStorage.removeItem(ACTIVE_KEY);
}
