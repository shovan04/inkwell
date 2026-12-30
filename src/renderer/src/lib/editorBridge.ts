import { EditorSelection } from '@codemirror/state'
import { EditorView } from '@codemirror/view'

let activeView: EditorView | null = null

export function setActiveEditorView(view: EditorView | null): void {
  activeView = view
}

export function getActiveEditorView(): EditorView | null {
  return activeView
}

export type FormatKind =
  | 'bold'
  | 'italic'
  | 'strike'
  | 'code'
  | 'codeblock'
  | 'link'
  | 'h1'
  | 'h2'
  | 'h3'
  | 'h4'
  | 'h5'
  | 'h6'
  | 'ul'
  | 'ol'
  | 'task'
  | 'quote'
  | 'hr'

type LineKind = 'ul' | 'ol' | 'task' | 'quote' | 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6'

function toggleInline(view: EditorView, before: string, after: string, placeholder: string): void {
  const { state } = view
  const tr = state.changeByRange((range) => {
    const sel = state.sliceDoc(range.from, range.to)

    // 1. Selection itself includes the markers: **text**
    if (sel.length >= before.length + after.length && sel.startsWith(before) && sel.endsWith(after)) {
      const inner = sel.slice(before.length, sel.length - after.length)
      return {
        changes: { from: range.from, to: range.to, insert: inner },
        range: EditorSelection.range(range.from, range.from + inner.length)
      }
    }

    // 2. Markers immediately around the selection (or cursor): **|text|**
    const beforeText = state.sliceDoc(Math.max(0, range.from - before.length), range.from)
    const afterText = state.sliceDoc(range.to, Math.min(state.doc.length, range.to + after.length))
    if (beforeText === before && afterText === after) {
      return {
        changes: [
          { from: range.from - before.length, to: range.from, insert: '' },
          { from: range.to, to: range.to + after.length, insert: '' }
        ],
        range: EditorSelection.range(range.from - before.length, range.to - before.length)
      }
    }

    // 3. Selection sits inside markers on the same line: **some |text| here**
    const line = state.doc.lineAt(range.from)
    const endLine = state.doc.lineAt(range.to)
    if (line.number === endLine.number) {
      const lead = state.sliceDoc(line.from, range.from)
      const openIdx = lead.lastIndexOf(before)
      if (openIdx !== -1) {
        const trail = state.sliceDoc(range.to, endLine.to)
        const closeIdx = trail.indexOf(after)
        if (closeIdx !== -1) {
          const openPos = line.from + openIdx
          const closePos = range.to + closeIdx
          return {
            changes: [
              { from: openPos, to: openPos + before.length, insert: '' },
              { from: closePos, to: closePos + after.length, insert: '' }
            ],
            range: EditorSelection.range(range.from - before.length, range.to - before.length)
          }
        }
      }
    }

    // 4. Wrap
    const content = sel || placeholder
    return {
      changes: { from: range.from, to: range.to, insert: before + content + after },
      range: EditorSelection.range(range.from + before.length, range.from + before.length + content.length)
    }
  })
  view.dispatch(tr, { scrollIntoView: true, userEvent: 'input.format' })
  view.focus()
}

const ANY_MARKER = /^(?:#{1,6}\s+|>\s?|[-*+]\s+\[[ xX]\]\s+|[-*+]\s+|\d+[.)]\s+)/
const STRIP: Record<Exclude<LineKind, 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6'>, RegExp> = {
  ul: /^[-*+]\s+(?!\[[ xX]\]\s)/,
  ol: /^\d+[.)]\s+/,
  task: /^[-*+]\s+\[[ xX]\]\s+/,
  quote: /^>\s?/
}

function headingLevel(kind: LineKind): number | null {
  return /^h[1-6]$/.test(kind) ? Number(kind[1]) : null
}

function applyLineFormat(view: EditorView, kind: LineKind): void {
  const { state } = view
  const range = state.selection.main
  const first = state.doc.lineAt(range.from)
  const last = state.doc.lineAt(range.to)
  const lineNums: number[] = []
  for (let n = first.number; n <= last.number; n++) lineNums.push(n)

  const level = headingLevel(kind)
  const classify = (text: string): LineKind | 'heading' | null => {
    if (/^\s*[-*+]\s+\[[ xX]\]\s+/.test(text)) return 'task'
    if (/^\s*[-*+]\s+/.test(text)) return 'ul'
    if (/^\s*\d+[.)]\s+/.test(text)) return 'ol'
    if (/^\s*>\s?/.test(text)) return 'quote'
    if (/^\s*#{1,6}\s+/.test(text)) return 'heading'
    return null
  }

  const nonEmpty = lineNums.filter((n) => state.doc.line(n).text.trim().length > 0)
  const targets = nonEmpty.length > 0 ? nonEmpty : [first.number]
  const hasKind = (text: string): boolean => {
    if (level !== null) return new RegExp('^\\s*#{' + level + '}\\s+').test(text)
    return classify(text) === kind
  }
  const allHave = targets.every((n) => hasKind(state.doc.line(n).text))

  const changes: { from: number; to: number; insert: string }[] = []
  let counter = 0

  for (const n of lineNums) {
    const line = state.doc.line(n)
    const text = line.text
    if (text.trim().length === 0 && lineNums.length > 1) continue
    const m = text.match(/^(\s*)(.*)$/)
    const indent = m ? m[1] : ''
    let rest = m ? m[2] : text

    if (allHave) {
      if (level !== null) rest = rest.replace(new RegExp('^#{' + level + '}\\s+'), '')
      else rest = rest.replace(STRIP[kind as Exclude<LineKind, 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6'>], '')
      changes.push({ from: line.from, to: line.to, insert: indent + rest })
      continue
    }

    // Adding the marker: replace any existing block marker with the new one.
    if (kind === 'quote') {
      rest = `> ${rest}`
    } else {
      rest = rest.replace(ANY_MARKER, '')
      let marker: string
      if (kind === 'ul') marker = '- '
      else if (kind === 'task') marker = '- [ ] '
      else if (kind === 'ol') {
        counter += 1
        marker = `${counter}. `
      } else {
        marker = '#'.repeat(level ?? 1) + ' '
      }
      rest = marker + rest
    }
    changes.push({ from: line.from, to: line.to, insert: indent + rest })
  }

  const probe = state.update({ changes })
  const newFirst = probe.state.doc.lineAt(probe.changes.mapPos(first.from, -1))
  const newLast = probe.state.doc.lineAt(probe.changes.mapPos(last.to, 1))
  const selection = range.empty ? EditorSelection.cursor(newFirst.to) : EditorSelection.range(newFirst.from, newLast.to)
  view.dispatch({ changes, selection, scrollIntoView: true, userEvent: 'input.format' })
  view.focus()
}

function applyLink(view: EditorView): void {
  const { state } = view
  const tr = state.changeByRange((range) => {
    const sel = state.sliceDoc(range.from, range.to)
    const text = sel || 'link text'
    const insert = `[${text}](url)`
    const urlStart = range.from + 1 + text.length + 2
    return {
      changes: { from: range.from, to: range.to, insert },
      range: EditorSelection.range(urlStart, urlStart + 3)
    }
  })
  view.dispatch(tr, { scrollIntoView: true, userEvent: 'input.format' })
  view.focus()
}

function applyCodeBlock(view: EditorView): void {
  const { state } = view
  const tr = state.changeByRange((range) => {
    const sel = state.sliceDoc(range.from, range.to)
    if (sel.length > 0) {
      const insert = '```\n' + sel + (sel.endsWith('\n') ? '' : '\n') + '```'
      return {
        changes: { from: range.from, to: range.to, insert },
        range: EditorSelection.cursor(range.from + insert.length)
      }
    }
    const insert = '```\n\n```'
    return {
      changes: { from: range.from, to: range.to, insert },
      range: EditorSelection.cursor(range.from + 4)
    }
  })
  view.dispatch(tr, { scrollIntoView: true, userEvent: 'input.format' })
  view.focus()
}

function applyHorizontalRule(view: EditorView): void {
  const { state } = view
  const range = state.selection.main
  const line = state.doc.lineAt(range.to)
  const insertAt = line.to
  const insert = '\n\n---\n'
  view.dispatch({
    changes: { from: insertAt, to: insertAt, insert },
    selection: EditorSelection.cursor(insertAt + insert.length),
    scrollIntoView: true,
    userEvent: 'input.format'
  })
  view.focus()
}

/** Applies a formatting command to the active editor. Returns false when no editor is mounted. */
export function applyFormat(kind: FormatKind): boolean {
  const view = activeView
  if (!view) return false
  switch (kind) {
    case 'bold':
      toggleInline(view, '**', '**', 'bold text')
      return true
    case 'italic':
      toggleInline(view, '*', '*', 'italic text')
      return true
    case 'strike':
      toggleInline(view, '~~', '~~', 'strikethrough')
      return true
    case 'code':
      toggleInline(view, '`', '`', 'code')
      return true
    case 'codeblock':
      applyCodeBlock(view)
      return true
    case 'link':
      applyLink(view)
      return true
    case 'hr':
      applyHorizontalRule(view)
      return true
    default:
      applyLineFormat(view, kind)
      return true
  }
}

/** Moves the cursor to a 1-based line and scrolls it into the middle of the editor. */
export function revealLine(lineNumber: number): boolean {
  const view = activeView
  if (!view) return false
  const n = Math.max(1, Math.min(view.state.doc.lines, lineNumber))
  const line = view.state.doc.line(n)
  view.dispatch({
    selection: EditorSelection.cursor(line.from),
    effects: EditorView.scrollIntoView(line.from, { y: 'center' })
  })
  view.focus()
  return true
}

export function insertAtRange(from: number, to: number, text: string): boolean {
  const view = activeView
  if (!view) return false
  const pos = Math.min(view.state.doc.length, from)
  view.dispatch({
    changes: { from: Math.min(pos, to), to: Math.min(view.state.doc.length, to), insert: text },
    selection: EditorSelection.cursor(Math.min(pos, to) + text.length),
    scrollIntoView: true,
    userEvent: 'input.complete'
  })
  view.focus()
  return true
}

/** Text before the cursor on the current line, used to detect `[[` triggers. */
export function textBeforeCursor(view: EditorView): string {
  const range = view.state.selection.main
  const line = view.state.doc.lineAt(range.from)
  return view.state.sliceDoc(line.from, range.from)
}
