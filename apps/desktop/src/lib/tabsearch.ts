export interface TabInfo { id: string; title: string; text: string; }
export interface TabMatch { tabId: string; tabTitle: string; line: number; offset: number; length: number; snippet: string; }

export function searchTabs(tabs: TabInfo[], query: string, limit = 50): TabMatch[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const out: TabMatch[] = [];
  for (const t of tabs) {
    const lines = t.text.split("\n");
    let offset = 0;
    for (let i = 0; i < lines.length; i++) {
      const idx = lines[i].toLowerCase().indexOf(q);
      if (idx >= 0) {
        out.push({ tabId: t.id, tabTitle: t.title, line: i + 1, offset: offset + idx, length: q.length, snippet: lines[i].trim() });
        if (out.length >= limit) return out;
      }
      offset += lines[i].length + 1;
    }
  }
  return out;
}
