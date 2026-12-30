import { useEffect, useRef, type CSSProperties, type ReactNode } from 'react'
import { Compartment, EditorState } from '@codemirror/state'
import {
  EditorView,
  crosshairCursor,
  drawSelection,
  dropCursor,
  highlightActiveLine,
  highlightActiveLineGutter,
  highlightSpecialChars,
  keymap,
  lineNumbers,
  rectangularSelection
} from '@codemirror/view'
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands'
import { markdown, markdownLanguage } from '@codemirror/lang-markdown'
import { languages } from '@codemirror/language-data'
import { bracketMatching, indentOnInput, syntaxHighlighting, HighlightStyle } from '@codemirror/language'
import { highlightSelectionMatches, searchKeymap } from '@codemirror/search'
import { tags as t } from '@lezer/highlight'
import { useStore } from '../store/useStore'
import { EDITOR_FONTS } from '../data/themes'
import { getActiveEditorView, setActiveEditorView } from '../lib/editorBridge'

const inkwellHighlight = HighlightStyle.define([
  {
    tag: [t.keyword, t.operatorKeyword, t.definitionKeyword, t.modifier, t.controlKeyword, t.moduleKeyword, t.self],
    color: 'var(--syn-keyword)'
  },
  { tag: [t.string, t.docString, t.character, t.attributeValue, t.regexp, t.escape], color: 'var(--syn-string)' },
  { tag: [t.number, t.integer, t.float, t.bool, t.null, t.atom, t.unit, t.literal], color: 'var(--syn-number)' },
  { tag: [t.comment, t.lineComment, t.blockComment, t.docComment], color: 'var(--syn-comment)', fontStyle: 'italic' },
  { tag: [t.function(t.variableName), t.function(t.propertyName), t.labelName], color: 'var(--syn-function)' },
  { tag: [t.variableName, t.definition(t.variableName)], color: 'var(--syn-variable)' },
  { tag: [t.typeName, t.className, t.namespace, t.standard(t.typeName), t.standard(t.name)], color: 'var(--syn-type)' },
  { tag: [t.tagName, t.angleBracket], color: 'var(--syn-tag)' },
  { tag: [t.attributeName, t.propertyName], color: 'var(--syn-property)' },
  {
    tag: [
      t.operator,
      t.derefOperator,
      t.arithmeticOperator,
      t.logicOperator,
      t.bitwiseOperator,
      t.compareOperator,
      t.updateOperator,
      t.definitionOperator,
      t.typeOperator,
      t.controlOperator
    ],
    color: 'var(--syn-operator)'
  },
  { tag: [t.punctuation, t.separator, t.bracket, t.squareBracket, t.paren, t.brace], color: 'var(--syn-punctuation)' },
  { tag: t.heading1, color: 'var(--syn-heading)', fontWeight: '700', fontSize: '1.5em' },
  { tag: t.heading2, color: 'var(--syn-heading)', fontWeight: '700', fontSize: '1.3em' },
  { tag: t.heading3, color: 'var(--syn-heading)', fontWeight: '700', fontSize: '1.15em' },
  { tag: t.heading4, color: 'var(--syn-heading)', fontWeight: '600', fontSize: '1.06em' },
  { tag: [t.heading5, t.heading6, t.heading], color: 'var(--syn-heading)', fontWeight: '600' },
  { tag: t.link, color: 'var(--syn-link)' },
  { tag: [t.url, t.monospace], color: 'var(--syn-url)' },
  { tag: t.quote, color: 'var(--text-2)', fontStyle: 'italic' },
  { tag: t.emphasis, fontStyle: 'italic' },
  { tag: t.strong, fontWeight: '700' },
  { tag: t.strikethrough, textDecoration: 'line-through' },
  {
    tag: [t.meta, t.documentMeta, t.annotation, t.processingInstruction, t.contentSeparator],
    color: 'var(--syn-meta)'
  },
  { tag: [t.inserted, t.changed], color: 'var(--syn-inserted)' },
  { tag: t.deleted, color: 'var(--syn-deleted)' },
  { tag: t.invalid, color: 'var(--syn-invalid)' }
])

export interface CursorInfo {
  line: number
  col: number
  selected: number
}

export interface NoteEditorProps {
  noteId: string
  value: string
  onChange: (value: string) => void
  editable?: boolean
  /** When true (default for editable editors) this instance becomes the target for formatting commands. */
  registerAsActive?: boolean
  onCursor?: (info: CursorInfo) => void
  /** Called when the user finishes typing `[[`, with the range of those two characters. */
  onOpenLinkPicker?: (from: number, to: number) => void
  /** Increment to remount internal extensions that depend on preferences (line numbers, wrapping, spellcheck). */
  lineNumbers?: boolean
  lineWrapping?: boolean
  spellcheck?: boolean
  className?: string
}

/**
 * CodeMirror 6 Markdown editor. The component is keyed by note id by its parent, so switching
 * notes remounts it with a clean history. External value changes (template applied, task toggled
 * in preview, undo from a backup restore) are diffed against the current document and applied
 * without re-triggering onChange.
 */
export function NoteEditor({
  noteId,
  value,
  onChange,
  editable = true,
  registerAsActive = true,
  onCursor,
  onOpenLinkPicker,
  lineNumbers: showLineNumbers = true,
  lineWrapping = true,
  spellcheck = false,
  className
}: NoteEditorProps): ReactNode {
  const hostRef = useRef<HTMLDivElement>(null)
  const viewRef = useRef<EditorView | null>(null)
  const applyingExternal = useRef(false)
  const onChangeRef = useRef(onChange)
  const onCursorRef = useRef(onCursor)
  const onOpenLinkPickerRef = useRef(onOpenLinkPicker)
  const valueRef = useRef(value)
  const editableRef = useRef(editable)
  const registerRef = useRef(editable && registerAsActive)
  const editableCompartment = useRef(new Compartment()).current
  onChangeRef.current = onChange
  onCursorRef.current = onCursor
  onOpenLinkPickerRef.current = onOpenLinkPicker
  valueRef.current = value
  editableRef.current = editable
  registerRef.current = editable && registerAsActive

  const fontKey = useStore((s) => s.settings.editorFont)
  const fontSize = useStore((s) => s.settings.editorFontSize)
  const lineHeight = useStore((s) => s.settings.editorLineHeight)

  useEffect(() => {
    const host = hostRef.current
    if (!host) return

    const extensions = [
      ...(showLineNumbers ? [lineNumbers()] : []),
      history(),
      drawSelection(),
      dropCursor(),
      EditorState.allowMultipleSelections.of(true),
      indentOnInput(),
      bracketMatching(),
      highlightActiveLine(),
      highlightActiveLineGutter(),
      highlightSpecialChars(),
      highlightSelectionMatches({ highlightWordAroundCursor: false, minSelectionLength: 3 }),
      rectangularSelection(),
      crosshairCursor(),
      ...(lineWrapping ? [EditorView.lineWrapping] : []),
      markdown({ base: markdownLanguage, codeLanguages: languages, addKeymap: true }),
      syntaxHighlighting(inkwellHighlight),
      keymap.of([...defaultKeymap, ...historyKeymap, ...searchKeymap, indentWithTab]),
      EditorView.contentAttributes.of({
        spellcheck: spellcheck ? 'true' : 'false',
        autocorrect: 'off',
        autocapitalize: 'off'
      }),
      EditorView.domEventHandlers({
        focus: () => {
          if (registerRef.current && viewRef.current) setActiveEditorView(viewRef.current)
        }
      }),
      editableCompartment.of(editable ? [] : [EditorState.readOnly.of(true), EditorView.editable.of(false)]),
      EditorView.updateListener.of((update) => {
        if (update.docChanged && !applyingExternal.current) {
          onChangeRef.current(update.state.doc.toString())
          if (editableRef.current) {
            const typed = update.transactions.some((tr) => tr.isUserEvent('input.type'))
            const sel = update.state.selection.main
            if (typed && sel.empty && sel.from >= 2) {
              const before = update.state.sliceDoc(sel.from - 2, sel.from)
              if (before === '[[' && !useStore.getState().noteLinkPicker) {
                onOpenLinkPickerRef.current?.(sel.from - 2, sel.from)
              }
            }
          }
        }
        if (update.docChanged || update.selectionSet) {
          const sel = update.state.selection.main
          const line = update.state.doc.lineAt(sel.head)
          onCursorRef.current?.({ line: line.number, col: sel.head - line.from + 1, selected: sel.to - sel.from })
        }
      })
    ]

    const view = new EditorView({
      state: EditorState.create({ doc: valueRef.current, extensions }),
      parent: host
    })
    viewRef.current = view
    if (editableRef.current && registerRef.current) setActiveEditorView(view)

    return () => {
      if (getActiveEditorView() === view) setActiveEditorView(null)
      view.destroy()
      viewRef.current = null
    }
    // The editor is intentionally created once per mount; preference changes remount via `key`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  // Toggle read-only state without remounting (e.g. a note moved to Trash while open).
  useEffect(() => {
    const view = viewRef.current
    if (!view) return
    view.dispatch({
      effects: editableCompartment.reconfigure(editable ? [] : [EditorState.readOnly.of(true), EditorView.editable.of(false)])
    })
    if (registerAsActive && editable) setActiveEditorView(view)
    else if (getActiveEditorView() === view) setActiveEditorView(null)
  }, [editable, registerAsActive, editableCompartment])

  // Push external value changes into the document.
  useEffect(() => {
    const view = viewRef.current
    if (!view) return
    const current = view.state.doc.toString()
    if (current === value) return
    applyingExternal.current = true
    try {
      view.dispatch({ changes: { from: 0, to: current.length, insert: value } })
    } finally {
      applyingExternal.current = false
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [value])

  const style = {
    '--editor-font-family': EDITOR_FONTS[fontKey],
    '--editor-font-size': `${fontSize}px`,
    '--editor-line-height': String(lineHeight)
  } as CSSProperties

  return <div ref={hostRef} className={`note-editor ${className ?? ''}`} style={style} data-note-id={noteId} />
}
