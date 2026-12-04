export interface Settings {
  theme: "dark" | "light";
  fontSize: number;
  diffPreview: boolean;
}

const KEY = "textbop.settings";

export function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) return { theme: "dark", fontSize: 14, diffPreview: true, ...JSON.parse(raw) };
  } catch { /* ignore */ }
  return { theme: "dark", fontSize: 14, diffPreview: true };
}

export function saveSettings(s: Settings): void {
  localStorage.setItem(KEY, JSON.stringify(s));
}
