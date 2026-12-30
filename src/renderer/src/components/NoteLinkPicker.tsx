import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { CornerDownLeft, FileText, Link2, Search } from 'lucide-react'
import { useStore } from '../store/useStore'
import { noteLinkMarkdown } from '../lib/actions'
import { getActiveEditorView, insertAtRange } from '../lib/editorBridge'
import { notebookPathLabel } from '../lib/notebooks'
import { searchNotesByTitle } from '../lib/noteLookup'
import { titleOrUntitled } from '../lib/text'
import { cx } from './ui'
import type { Note } from '../types'

const PICKER_WIDTH = 430
const PICKER_HEIGHT = 330

function clampPos(left: number, top: number): { left: number; top: number } {
  const maxLeft = Math.max(12, window.innerWidth - PICKER_WIDTH - 12)
  const maxTop = Math.max(12, window.innerHeight - PICKER_HEIGHT - 12)
  return {
    left: Math.min(Math.max(12, left), maxLeft),
    top: Math.min(Math.max(12, top), maxTop)
  }
}

function PickerInner({ from, to }: { from: number; to: number }): ReactNode {
  const notes = useStore((s) => s.notes)
  const notebooks = useStore((s) => s.notebooks)
  const currentId = useStore((s) => s.selectedNoteId)
  const [query, setQuery] = useState('')
  const [active, setActive] = useState(0)
  const inputRef = useRef<HTMLInputElement>(null)
  const listRef = useRef<HTMLDivElement>(null)

  const [pos] = useState(() => {
    const view = getActiveEditorView()
    let left = (window.innerWidth - PICKER_WIDTH) / 2
    let top = Math.min(170, window.innerHeight * 0.2)
    try {
      const coords = view?.coordsAtPos(from)
      if (coords) {
        left = coords.left
        top = coords.bottom + 8
        if (top + PICKER_HEIGHT > window.innerHeight - 12) top = coords.top - PICKER_HEIGHT - 8
      }
    } catch {
      /* use the centred fallback */
    }
    return clampPos(left, top)
  })

  const results = useMemo(
    () => searchNotesByTitle(notes, query, currentId ?? undefined, 9),
    [notes, query, currentId]
  )

  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  useEffect(() => {
    setActive(0)
  }, [query])

  useEffect(() => {
    if (active > results.length - 1) setActive(Math.max(0, results.length - 1))
  }, [results.length, active])

  useEffect(() => {
    const el = listRef.current?.querySelector('.link-picker-item.is-active')
    el?.scrollIntoView({ block: 'nearest' })
  }, [active, results])

  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.key === 'Escape') {
        e.preventDefault()
        e.stopPropagation()
        useStore.getState().closeNoteLinkPicker()
      }
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  }, [])

  const choose = (note: Note | undefined): void => {
    if (!note) return
    const ok = insertAtRange(from, to, noteLinkMarkdown(note))
    useStore.getState().closeNoteLinkPicker()
    if (!ok) useStore.getState().pushToast('Could not insert the link here', { kind: 'error' })
  }

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>): void => {
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      if (results.length > 0) setActive((i) => (i + 1) % results.length)
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      if (results.length > 0) setActive((i) => (i - 1 + results.length) % results.length)
    } else if (e.key === 'Enter') {
      e.preventDefault()
      choose(results[active])
    } else if (e.key === 'Tab') {
      e.preventDefault()
      if (results.length > 0) setActive((i) => (i + 1) % results.length)
    }
  }

  return (
    <div
      className="link-picker-backdrop"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) useStore.getState().closeNoteLinkPicker()
      }}
    >
      <div
        className="link-picker"
        role="dialog"
        aria-label="Link to note"
        style={{ left: pos.left, top: pos.top, width: PICKER_WIDTH }}
      >
        <div className="link-picker-input-row">
          <Link2 size={15} className="link-picker-icon" />
          <input
            ref={inputRef}
            className="link-picker-input"
            type="text"
            value={query}
            placeholder="Link to a note — type to search by title…"
            aria-label="Search notes to link"
            spellCheck={false}
            autoComplete="off"
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={onKeyDown}
          />
          <kbd className="kbd">esc</kbd>
        </div>

        <div className="link-picker-list" ref={listRef} role="listbox" aria-label="Notes">
          {results.map((n, i) => {
            const book = notebooks.find((b) => b.id === n.bookId)
            return (
              <div
                key={n.id}
                role="option"
                aria-selected={i === active}
                className={cx('link-picker-item', i === active && 'is-active')}
                onMouseEnter={() => setActive(i)}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => choose(n)}
              >
                <FileText size={14} className="link-picker-item-icon" />
                <span className="link-picker-item-title">{titleOrUntitled(n)}</span>
                <span className="link-picker-item-book">{notebookPathLabel(notebooks, book?.id ?? n.bookId)}</span>
                {i === active && <CornerDownLeft size={13} className="link-picker-item-enter" />}
              </div>
            )
          })}
          {results.length === 0 && (
            <div className="link-picker-empty">
              <Search size={20} strokeWidth={1.5} />
              <div>{query.trim() ? <>No notes match “{query.trim()}”</> : 'No other notes to link to yet. Create another note first.'}</div>
            </div>
          )}
        </div>

        <div className="link-picker-footer">
          <span>
            <kbd className="kbd">↑</kbd> <kbd className="kbd">↓</kbd> choose
          </span>
          <span>
            <kbd className="kbd">↵</kbd> insert link
          </span>
          <span className="flex-spacer" />
          <span className="link-picker-format">
            <code className="inline-code">{'[Title](inkwell://note/…)'}</code>
          </span>
        </div>
      </div>
    </div>
  )
}

/**
 * Popover opened when the user types `[[` in the editor. Inserts a Markdown link to the chosen note
 * in place of the two brackets. Cancel (esc) leaves `[[` untouched.
 */
export function NoteLinkPicker(): ReactNode {
  const picker = useStore((s) => s.noteLinkPicker)
  if (!picker) return null
  return createPortal(<PickerInner key={`${picker.from}:${picker.to}`} from={picker.from} to={picker.to} />, document.body)
}
