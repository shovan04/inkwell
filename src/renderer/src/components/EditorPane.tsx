import { useEffect, useMemo, useState, type ReactNode } from 'react'
import {
  AlertTriangle,
  ChevronDown,
  ClipboardCopy,
  Columns2,
  Copy,
  Ellipsis,
  Eye,
  FileDown,
  FileText,
  FolderInput,
  Link2,
  Pin,
  Plus,
  RotateCcw,
  SquarePen,
  Trash2
} from 'lucide-react'
import { useStore } from '../store/useStore'
import {
  STATUS_LABELS,
  STATUS_ORDER
} from '../data/themes'
import { countWords } from '../lib/text'
import { flattenNotebooks, notebookPathLabel } from '../lib/notebooks'
import { formatDateTime } from '../lib/time'
import { copyNoteLink, copyNoteMarkdown, exportNote } from '../lib/actions'
import { shortcutLabel } from '../lib/shortcuts'
import { getActiveEditorView } from '../lib/editorBridge'
import { NoteEditor, type CursorInfo } from './NoteEditor'
import { FormatToolbar } from './FormatToolbar'
import { MarkdownPreview } from './MarkdownPreview'
import { TagEditor } from './TagEditor'
import { NotebookIcon, cx, notebookIcon } from './ui'
import type { MenuItemDef, Note, NoteStatus } from '../types'

function EmptyEditor({ inTrash }: { inTrash: boolean }): ReactNode {
  const newShortcut = shortcutLabel('note:new')
  const paletteShortcut = shortcutLabel('nav:palette')
  return (
    <div className="editor-empty">
      <div className="editor-empty-icon">
        <FileText size={34} strokeWidth={1.4} />
      </div>
      <div className="editor-empty-title">{inTrash ? 'Nothing selected' : 'No note open'}</div>
      <div className="editor-empty-text">
        {inTrash
          ? 'Pick a note from Trash to read it, restore it, or delete it permanently.'
          : 'Create a new note, pick a template, or press the shortcut below to jump to any note with Telescope.'}
      </div>
      <div className="editor-empty-actions">
        {!inTrash && (
          <button type="button" className="btn primary" onClick={() => useStore.getState().createNote()}>
            <SquarePen size={14} /> New Note {newShortcut && <kbd className="kbd on-accent">{newShortcut}</kbd>}
          </button>
        )}
        <button type="button" className="btn" onClick={() => useStore.getState().openPalette()}>
          Telescope {paletteShortcut && <kbd className="kbd">{paletteShortcut}</kbd>}
        </button>
      </div>
    </div>
  )
}

export function EditorPane(): ReactNode {
  const notes = useStore((s) => s.notes)
  const notebooks = useStore((s) => s.notebooks)
  const selectedNoteId = useStore((s) => s.selectedNoteId)
  const view = useStore((s) => s.view)
  const editorMode = useStore((s) => s.settings.editorMode)
  const showToolbar = useStore((s) => s.settings.showToolbar)
  const showLineNumbers = useStore((s) => s.settings.showLineNumbers)
  const lineWrapping = useStore((s) => s.settings.lineWrapping)
  const spellcheck = useStore((s) => s.settings.spellcheck)

  const note = useMemo<Note | null>(() => {
    const found = notes.find((n) => n.id === selectedNoteId && !n.isTemplate)
    return found ?? null
  }, [notes, selectedNoteId])

  const [cursor, setCursor] = useState<CursorInfo>({ line: 1, col: 1, selected: 0 })

  const noteId = note?.id ?? null
  const noteBody = note?.body ?? ''
  const words = useMemo(() => countWords(noteBody), [noteBody])

  useEffect(() => {
    setCursor({ line: 1, col: 1, selected: 0 })
  }, [noteId])

  if (!note) {
    return (
      <section className="editor-pane" aria-label="Editor">
        <EmptyEditor inTrash={view.type === 'trash'} />
      </section>
    )
  }

  const readOnly = note.deletedAt !== null
  const book = notebooks.find((b) => b.id === note.bookId)
  const pathLabel = notebookPathLabel(notebooks, note.bookId) || 'Notebook'

  const patch = (p: Partial<Pick<Note, 'title' | 'body' | 'bookId' | 'tags' | 'status' | 'pinned'>>): void => {
    useStore.getState().updateNote(note.id, p)
  }

  const openNotebookMenu = (e: React.MouseEvent<HTMLButtonElement>): void => {
    const s = useStore.getState()
    const flat = flattenNotebooks(s.notebooks)
    const items: MenuItemDef[] = flat.map(({ notebook, path }) => ({
      label: path.map((p) => p.name).join(' / '),
      icon: notebookIcon(notebook.icon),
      checked: notebook.id === note.bookId,
      onClick: () => {
        s.updateNote(note.id, { bookId: notebook.id })
        useStore.getState().pushToast(`Moved to ${notebook.name}`, { duration: 2000 })
      }
    }))
    items.push(
      { separator: true },
      {
        label: 'New Notebook…',
        icon: Plus,
        onClick: () => useStore.getState().openDialog({ kind: 'new-notebook', parentId: note.bookId })
      }
    )
    s.openMenu({ x: e.clientX, y: e.clientY, items })
  }

  const openStatusMenu = (e: React.MouseEvent<HTMLButtonElement>): void => {
    const r = e.currentTarget.getBoundingClientRect()
    const items: MenuItemDef[] = [
      {
        label: STATUS_LABELS.none,
        dotColor: 'var(--text-3)',
        checked: note.status === 'none',
        onClick: () => patch({ status: 'none' })
      },
      ...STATUS_ORDER.map<MenuItemDef>((status) => ({
        label: STATUS_LABELS[status],
        dotColor: `var(--status-${status})`,
        checked: note.status === status,
        onClick: () => patch({ status: status as NoteStatus })
      }))
    ]
    useStore.getState().openMenu({ x: r.left, y: r.bottom + 4, items })
  }

  const openMoreMenu = (e: React.MouseEvent<HTMLButtonElement>): void => {
    const s = useStore.getState()
    const r = e.currentTarget.getBoundingClientRect()
    const items: MenuItemDef[] = []

    if (readOnly) {
      items.push(
        { label: 'Restore Note', icon: RotateCcw, onClick: () => useStore.getState().restoreNotes([note.id]) },
        {
          label: 'Restore to Notebook…',
          icon: FolderInput,
          onClick: () => useStore.getState().openDialog({ kind: 'move-notes', ids: [note.id], mode: 'restore' })
        },
        { separator: true },
        {
          label: 'Delete Permanently…',
          icon: Trash2,
          danger: true,
          onClick: () => useStore.getState().openDialog({ kind: 'confirm-delete-forever', ids: [note.id] })
        }
      )
      s.openMenu({ x: r.right - 232, y: r.bottom + 6, items })
      return
    }

    items.push(
      {
        label: note.pinned ? 'Unpin Note' : 'Pin Note',
        icon: Pin,
        hint: shortcutLabel('note:pin'),
        onClick: () => useStore.getState().togglePin(note.id)
      },
      {
        label: 'Duplicate Note',
        icon: Copy,
        hint: shortcutLabel('note:duplicate'),
        onClick: () => useStore.getState().duplicateNote(note.id)
      },
      { separator: true },
      {
        label: 'Move to Notebook…',
        icon: FolderInput,
        onClick: () => useStore.getState().openDialog({ kind: 'move-notes', ids: [note.id], mode: 'move' })
      },
      {
        label: 'Use Template…',
        icon: FileText,
        hint: shortcutLabel('note:template-picker'),
        onClick: () => useStore.getState().openTemplatePicker(note.id)
      },
      { separator: true },
      {
        label: 'Copy Note Link',
        icon: Link2,
        hint: shortcutLabel('note:copy-link'),
        onClick: () => void copyNoteLink(note.id)
      },
      {
        label: 'Copy as Markdown',
        icon: ClipboardCopy,
        onClick: () => void copyNoteMarkdown(note.id)
      },
      { label: 'Export as Markdown…', icon: FileDown, onClick: () => void exportNote(note.id, 'md') },
      { label: 'Export as HTML…', icon: FileDown, onClick: () => void exportNote(note.id, 'html') },
      { separator: true },
      {
        label: 'Distraction-Free Mode',
        icon: Eye,
        hint: shortcutLabel('nav:distraction-free'),
        checked: useStore.getState().distractionFree,
        onClick: () => useStore.getState().toggleDistractionFree()
      },
      { separator: true },
      {
        label: 'Move to Trash',
        icon: Trash2,
        hint: shortcutLabel('note:trash'),
        danger: true,
        onClick: () => useStore.getState().trashNotes([note.id])
      }
    )
    s.openMenu({ x: r.right - 236, y: r.bottom + 6, items })
  }

  const onTitleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>): void => {
    if (e.key === 'Enter') {
      e.preventDefault()
      e.currentTarget.blur()
      if (editorMode !== 'preview') getActiveEditorView()?.focus()
    } else if (e.key === 'Escape') {
      e.preventDefault()
      e.currentTarget.blur()
    } else if (e.key === 'ArrowDown' && editorMode !== 'preview') {
      e.preventDefault()
      getActiveEditorView()?.focus()
    }
  }

  const showFormatBar = showToolbar && !readOnly && editorMode !== 'preview'

  return (
    <section className="editor-pane" aria-label="Editor">
      {readOnly && (
        <div className="trash-banner">
          <AlertTriangle size={14} />
          <span>
            This note is in Trash{note.deletedAt ? ` · deleted ${formatDateTime(note.deletedAt)}` : ''}. Restore it to edit.
          </span>
          <span className="flex-spacer" />
          <button type="button" className="btn sm" onClick={() => useStore.getState().restoreNotes([note.id])}>
            <RotateCcw size={13} /> Restore
          </button>
          <button
            type="button"
            className="btn ghost sm"
            onClick={() => useStore.getState().openDialog({ kind: 'move-notes', ids: [note.id], mode: 'restore' })}
          >
            <FolderInput size={13} /> Restore to…
          </button>
          <button
            type="button"
            className="btn ghost sm danger"
            onClick={() => useStore.getState().openDialog({ kind: 'confirm-delete-forever', ids: [note.id] })}
          >
            <Trash2 size={13} /> Delete…
          </button>
        </div>
      )}

      <header className="editor-header">
        <div className="editor-title-row drag-region">
          <input
            id="note-title-input"
            className="editor-title-input no-drag"
            type="text"
            value={note.title}
            placeholder="Untitled"
            aria-label="Note title"
            spellCheck={false}
            autoComplete="off"
            readOnly={readOnly}
            onChange={(e) => patch({ title: e.target.value })}
            onKeyDown={onTitleKeyDown}
          />
          <div className="editor-title-actions no-drag">
            {!readOnly && (
              <button
                type="button"
                className={cx('icon-btn', note.pinned && 'is-on')}
                title={note.pinned ? 'Unpin note' : `Pin note${shortcutLabel('note:pin') ? ` (${shortcutLabel('note:pin')})` : ''}`}
                aria-pressed={note.pinned}
                onClick={() => useStore.getState().togglePin(note.id)}
              >
                <Pin size={16} fill={note.pinned ? 'currentColor' : 'none'} />
              </button>
            )}
            <div className="segmented" role="group" aria-label="Editor mode">
              <button
                type="button"
                className={cx(editorMode === 'edit' && 'is-active')}
                title={`Editor only${shortcutLabel('view:mode-edit') ? ` (${shortcutLabel('view:mode-edit')})` : ''}`}
                aria-pressed={editorMode === 'edit'}
                onClick={() => useStore.getState().setEditorMode('edit')}
              >
                <SquarePen size={14} />
              </button>
              <button
                type="button"
                className={cx(editorMode === 'split' && 'is-active')}
                title={`Side-by-side preview${shortcutLabel('view:split') ? ` (${shortcutLabel('view:split')})` : ''}`}
                aria-pressed={editorMode === 'split'}
                onClick={() => useStore.getState().toggleSplitPreview()}
              >
                <Columns2 size={14} />
              </button>
              <button
                type="button"
                className={cx(editorMode === 'preview' && 'is-active')}
                title={`Preview only${shortcutLabel('view:toggle-preview') ? ` (${shortcutLabel('view:toggle-preview')})` : ''}`}
                aria-pressed={editorMode === 'preview'}
                onClick={() => useStore.getState().toggleEditorPreview()}
              >
                <Eye size={14} />
              </button>
            </div>
            <button type="button" className="icon-btn" title="Note actions" aria-label="Note actions" onClick={openMoreMenu}>
              <Ellipsis size={17} />
            </button>
          </div>
        </div>

        <div className="editor-meta-row no-drag">
          {readOnly ? (
            <span className="meta-static">
              <NotebookIcon name={book?.icon} size={14} />
              <span>{pathLabel}</span>
            </span>
          ) : (
            <button type="button" className="meta-btn" title="Move note to another notebook" onClick={openNotebookMenu}>
              <NotebookIcon name={book?.icon} size={14} />
              <span className="meta-btn-label">{pathLabel}</span>
              <ChevronDown size={12} />
            </button>
          )}
          {!readOnly && (
            <button type="button" className="meta-btn" title="Set status" onClick={openStatusMenu}>
              <span className="status-dot" style={{ background: `var(--status-${note.status})` }} />
              <span>{STATUS_LABELS[note.status]}</span>
              <ChevronDown size={12} />
            </button>
          )}
          {!readOnly && <TagEditor note={note} compact />}
          <span className="flex-spacer" />
          {readOnly && <span className="meta-static is-muted">Read-only while in Trash</span>}
        </div>

        {showFormatBar && <FormatToolbar />}
      </header>

      <div className={cx('editor-content', editorMode === 'split' && 'is-split', editorMode === 'preview' && 'is-preview')}>
        {editorMode !== 'preview' && (
          <div className="editor-pane-col">
            <NoteEditor
              key={`${note.id}:${showLineNumbers}:${lineWrapping}:${spellcheck}`}
              noteId={note.id}
              value={note.body}
              onChange={(value) => useStore.getState().updateNote(note.id, { body: value })}
              editable={!readOnly}
              registerAsActive={!readOnly}
              lineNumbers={showLineNumbers}
              lineWrapping={lineWrapping}
              spellcheck={spellcheck}
              onCursor={setCursor}
              onOpenLinkPicker={(from, to) => useStore.getState().openNoteLinkPicker(from, to)}
            />
          </div>
        )}
        {editorMode !== 'edit' && (
          <div className="preview-pane-col">
            <MarkdownPreview body={note.body} noteId={note.id} interactive={!readOnly} />
          </div>
        )}
      </div>

      <footer className="editor-status">
        <span className="status-item">
          {editorMode === 'preview' ? 'Preview' : editorMode === 'split' ? 'Side-by-side' : 'Markdown'}
          {readOnly ? ' · read-only' : ''}
        </span>
        {editorMode !== 'preview' && (
          <span className="status-item">
            Ln {cursor.line}, Col {cursor.col}
            {cursor.selected > 0 ? ` · ${cursor.selected} selected` : ''}
          </span>
        )}
        <span className="flex-spacer" />
        <span className="status-item">
          {words} {words === 1 ? 'word' : 'words'}
        </span>
        <span className="status-item">{note.body.length} chars</span>
      </footer>
    </section>
  )
}
