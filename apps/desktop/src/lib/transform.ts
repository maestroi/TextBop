// Pure helpers for safe transformation requests.

/** Convert a CodeMirror UTF-16 offset to a UTF-8 byte offset. */
export function utf16ToUtf8Offset(doc: string, utf16Offset: number): number {
  let utf16 = 0;
  let utf8 = 0;
  for (let i = 0; i < doc.length; i++) {
    if (utf16 >= utf16Offset) break;
    const code = doc.charCodeAt(i);
    const units = code >= 0xD800 && code <= 0xDBFF ? 2 : 1;
    const ch = units === 2 ? doc.slice(i, i + 2) : doc[i];
    utf16 += units;
    utf8 += new TextEncoder().encode(ch).length;
    if (units === 2) i++;
  }
  return utf8;
}

/** Convert a UTF-8 byte offset to a CodeMirror UTF-16 offset. */
export function utf8ToUtf16Offset(doc: string, utf8Offset: number): number {
  let utf8 = 0;
  let utf16 = 0;
  for (let i = 0; i < doc.length; i++) {
    const code = doc.charCodeAt(i);
    const units = code >= 0xD800 && code <= 0xDBFF ? 2 : 1;
    const ch = units === 2 ? doc.slice(i, i + 2) : doc[i];
    const len = new TextEncoder().encode(ch).length;
    if (utf8 + len > utf8Offset) break;
    utf8 += len;
    utf16 += units;
    if (units === 2) i++;
  }
  return utf16;
}

export interface TransformSnapshot {
  requestId: number;
  actionId: string;
  docRevision: number;
  input: string;
  selection: { from: number; to: number } | null; // UTF-16 offsets
  caret: number; // UTF-16 offset
}

export function isStale(snapshot: TransformSnapshot, currentRevision: number): boolean {
  return snapshot.docRevision !== currentRevision;
}
