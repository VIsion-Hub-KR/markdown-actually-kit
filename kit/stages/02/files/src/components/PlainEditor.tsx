import { editorText } from '../markdown/document';

type Props = { source: string; onChange: (text: string) => void };

/** Simple editor for the first stages: the Markdown text itself in a text box. Stage 7 replaces it with the Notion-style editor. */
export function PlainEditor({ source, onChange }: Props) {
  return <div className="plain-editor">
    <textarea aria-label="마크다운 편집" className="plain-editor-text" spellCheck={false} value={editorText(source)} placeholder="# 새 문서" onChange={event => onChange(event.target.value)} />
  </div>;
}
