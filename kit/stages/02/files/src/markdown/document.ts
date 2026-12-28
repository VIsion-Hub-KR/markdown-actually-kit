
/** Keep the bytes-as-text canonical until the user actually changes the document. */
export function editorText(source: string): string {
  return source.replace(/^\uFEFF/, '').replace(/\r\n/g, '\n');
}

export function preserveTextFormat(original: string, edited: string): string {
  const text = edited.replace(/^\uFEFF/, '').replace(/\r\n/g, '\n');
  const withNewlines = original.includes('\r\n') ? text.replace(/\n/g, '\r\n') : text;
  return (original.startsWith('\uFEFF') ? '\uFEFF' : '') + withNewlines;
}

export function applyUserEdit(original: string, previous: string, edited: string): string {
  // Merely mounting an editor or switching mode must never dirty a file.
  if (editorText(previous) === editorText(edited)) return previous;
  return preserveTextFormat(original, edited);
}
