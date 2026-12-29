export interface Settings {
  theme: "dark" | "light";
  fontSize: number;
  diffPreview: boolean;
  wordWrap: boolean;
}

const KEY = "textbop.settings";

export function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) return { theme: "dark", fontSize: 14, diffPreview: true, wordWrap: false, ...JSON.parse(raw) };
  } catch { /* ignore */ }
  return { theme: "dark", fontSize: 14, diffPreview: true, wordWrap: false };
}

export function saveSettings(s: Settings): void {
  localStorage.setItem(KEY, JSON.stringify(s));
}
