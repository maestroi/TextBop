/** Extract the command line from a snippet: drop comment/blank lines, trim, join with spaces. */
export function extractCommand(text: string): string {
  return text
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith("#"))
    .join(" ");
}
