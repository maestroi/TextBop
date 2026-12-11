export interface DiffLine {
  type: "same" | "add" | "del";
  text: string;
}

/** Lines above which the O(n·m) LCS diff is skipped (memory blowup). */
export const MAX_DIFF_LINES = 2_000;

/** True when a line diff is cheap enough to compute. */
export function canPreviewDiff(a: string, b: string): boolean {
  return a.split("\n").length <= MAX_DIFF_LINES && b.split("\n").length <= MAX_DIFF_LINES;
}

/** Simple line-level LCS diff. */
export function diffLines(a: string, b: string): DiffLine[] {
  const al = a.split("\n");
  const bl = b.split("\n");
  const n = al.length, m = bl.length;
  // LCS table
  const dp: number[][] = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      dp[i][j] = al[i] === bl[j] ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
    }
  }
  const out: DiffLine[] = [];
  let i = 0, j = 0;
  while (i < n && j < m) {
    if (al[i] === bl[j]) { out.push({ type: "same", text: al[i] }); i++; j++; }
    else if (dp[i + 1][j] >= dp[i][j + 1]) { out.push({ type: "del", text: al[i] }); i++; }
    else { out.push({ type: "add", text: bl[j] }); j++; }
  }
  while (i < n) { out.push({ type: "del", text: al[i++] }); }
  while (j < m) { out.push({ type: "add", text: bl[j++] }); }
  return out;
}
