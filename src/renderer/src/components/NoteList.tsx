import { useMemo, useRef, type ReactNode } from 'react'
import {
  ClipboardCopy,
  Copy,
  FileDown,
  FileText,
  FolderInput,
  Link2,
  Pin,
  PinOff,
  RotateCcw,
  Search,
  SquarePen,
  Star,
  Trash2,
  X
} from 'lucide-react'
import { useStore } from '../store/useStore'
import { currentHighlightTerms, visibleNotes } from '../store/selectors'
import { notebookPathLabel } from '../lib/notebooks'
import { STATUS_LABELS, STATUS_ORDER } from '../data/themes'
import { excerptAround, stripMarkdown, titleOrUntitled } from '../lib/text'
import { formatListDate } from '../lib/time'
import { shortcutLabel } from '../lib/shortcuts'
import { copyNoteLink, copyNoteMarkdown, exportNote } from '../lib/actions'
import { HighlightTermsText, cx } from './ui'
import type { MenuItemDef, Note, Notebook, Tag, View } from '../types'

export function viewTitle(view: View, notebooks: Notebook[], tags: Tag[]): string {
  switch (view.type) {
    case 'all':
      return 'All Notes'
    case 'pinned':
      return 'Pinned Notes'
    case 'templates':
      return 'Note Templates'
    case 'trash':
      return 'Trash'
    case 'notebook':
      return notebooks.find((b) => b.id === view.id)?.name ?? 'Notebook'
    case 'status':
      return STATUS_LABELS[view.status]
    case 'tag':
      return `#${tags.find((t) => t.id === view.id)?.name ?? 'Tag'}`
    default:
      return 'Notes'
  }
}

export function openNoteContextMenu(e: React.MouseEvent | { clientX: number; clientY: number }, note: Note): void {
  let s = useStore.getState()
  if (!s.selectedIds.includes(note.id)) {
    s.selectNote(note.id)
    s = useStore.getState()
  }
  const ids = s.selectedIds.length > 0 ? s.selectedIds : [note.id]
  const inTrash = note.deletedAt !== null
  const items: MenuItemDef[] = []

  if (inTrash) {
    const count = ids.length
    items.push(
      { label: count > 1 ? `Restore ${count} Notes` : 'Restore Note', icon: RotateCcw, onClick: () => useStore.getState().restoreNotes(ids) },
      {
        label: 'Restore to Notebook…',
        icon: FolderInput,
        onClick: () => useStore.getState().openDialog({ kind: 'move-notes', ids, mode: 'restore' })
      },
      { separator: true },
      {
        label: count > 1 ? `Delete ${count} Notes Permanently…` : 'Delete Permanently…',
        icon: Trash2,
        danger: true,
        onClick: () => useStore.getState().openDialog({ kind: 'confirm-delete-forever', ids })
      }
    )
  } else {
    const liveIds = ids.filter((id) => {
      const n = s.notes.find((x) => x.id === id)
      return n && !n.deletedAt && !n.isTemplate
    })
    items.push(
      {
        label: note.pinned ? 'Unpin Note' : 'Pin Note',
        icon: note.pinned ? PinOff : Pin,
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
        label: liveIds.length > 1 ? `Move ${liveIds.length} Notes to Notebook…` : 'Move to Notebook…',
        icon: FolderInput,
        onClick: () => useStore.getState().openDialog({ kind: 'move-notes', ids: liveIds, mode: 'move' })
      },
      {
        label: 'Use Template…',
        icon: FileText,
        disabled: liveIds.length !== 1,
        onClick: () => useStore.getState().openTemplatePicker(note.id)
      },
      { separator: true },
      {
        label: 'Copy Note Link',
        icon: Link2,
        hint: shortcutLabel('note:copy-link'),
        disabled: liveIds.length !== 1,
        onClick: () => void copyNoteLink(note.id)
      },
      {
        label: 'Copy as Markdown',
        icon: ClipboardCopy,
        disabled: liveIds.length !== 1,
        onClick: () => void copyNoteMarkdown(note.id)
      },
      {
        label: 'Export as Markdown…',
        icon: FileDown,
        disabled: liveIds.length !== 1,
        onClick: () => void exportNote(note.id, 'md')
      },
      {
        label: 'Export as HTML…',
        icon: FileDown,
        disabled: liveIds.length !== 1,
        onClick: () => void exportNote(note.id, 'html')
      },
      { separator: true },
      {
        label: liveIds.length > 1 ? `Move ${liveIds.length} Notes to Trash` : 'Move to Trash',
        icon: Trash2,
        hint: shortcutLabel('note:trash'),
        danger: true,
        onClick: () => useStore.getState().trashNotes(liveIds)
      }
    )
  }

  useStore.getState().openMenu({ x: e.clientX, y: e.clientY, items })
}

function NoteListItem({
  note,
  notebooks,
  tagsById,
  selected,
  active,
  multi,
  terms,
  inTrash
}: {
  note: Note
  notebooks: Notebook[]
  tagsById: Map<string, Tag>
  selected: boolean
  active: boolean
  multi: boolean
  terms: string[]
  inTrash: boolean
}): ReactNode {
  const title = titleOrUntitled(note)
  const plain = useMemo(() => stripMarkdown(note.body), [note.body])
  const snippetText = useMemo(() => {
    if (!plain) return ''
    if (terms.length > 0) return excerptAround(plain, terms, 62)
    return plain.length > 156 ? plain.slice(0, 156).trimEnd() + '…' : plain
  }, [plain, terms])

  const noteTags = note.tags.map((id) => tagsById.get(id)).filter((t): t is Tag => Boolean(t))
  const shownTags = noteTags.slice(0, 3)
  const moreTags = noteTags.length - shownTags.length
  const dateTs = inTrash && note.deletedAt ? note.deletedAt : note.updatedAt
  const bookLabel = inTrash ? notebookPathLabel(notebooks, note.trashedFromBookId ?? note.bookId) : ''

  return (
    <div
      className={cx('note-item', selected && 'is-selected', active && multi && 'is-active')}
      data-note-id={note.id}
      onClick={(e) =>
        useStore.getState().selectNote(note.id, {
          additive: e.metaKey || e.ctrlKey,
          range: e.shiftKey
        })
      }
      onContextMenu={(e) => {
        e.preventDefault()
        e.stopPropagation()
        openNoteContextMenu(e, note)
      }}
      role="option"
      aria-selected={selected}
      tabIndex={-1}
    >
      <div className="note-item-title-row">
        {note.status !== 'none' && (
          <span
            className="status-dot sm"
            style={{ background: `var(--status-${note.status})` }}
            title={STATUS_LABELS[note.status]}
          />
        )}
        {note.pinned && !inTrash && <Pin size={12} className="note-pin" />}
        <span className="note-item-title">
          <HighlightTermsText text={title} terms={terms} />
        </span>
      </div>
      <div className="note-item-meta-row">
        <span className="note-item-date">{formatListDate(dateTs)}</span>
        {inTrash && bookLabel && <span className="note-item-book">· {bookLabel}</span>}
        {inTrash && note.deletedAt && <span className="note-item-book">· deleted {formatListDate(note.deletedAt)}</span>}
        {shownTags.map((tag) => (
          <span key={tag.id} className="tag-pill sm" style={{ background: tag.color }} title={`#${tag.name}`}>
            {tag.name}
          </span>
        ))}
        {moreTags > 0 && <span className="note-item-more-tags">+{moreTags}</span>}
      </div>
      {snippetText && (
        <div className="note-item-snippet">
          <HighlightTermsText text={snippetText} terms={terms} />
        </div>
      )}
    </div>
  )
}

export function NoteList(): ReactNode {
  const notes = useStore((s) => s.notes)
  const notebooks = useStore((s) => s.notebooks)
  const tags = useStore((s) => s.tags)
  const view = useStore((s) => s.view)
  const selectedNoteId = useStore((s) => s.selectedNoteId)
  const selectedIds = useStore((s) => s.selectedIds)
  const search = useStore((s) => s.search)
  const searchGlobal = useStore((s) => s.searchGlobal)
  const workspaceId = useStore((s) => s.workspaceId)
  const sortOrder = useStore((s) => s.settings.sortOrder)
  const inputRef = useRef<HTMLInputElement>(null)

  const list = useMemo(
    () => visibleNotes(useStore.getState()),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [notes, notebooks, tags, view, search, searchGlobal, workspaceId, sortOrder]
  )
  const terms = useMemo(() => currentHighlightTerms({ search }), [search])
  const tagsById = useMemo(() => new Map(tags.map((t) => [t.id, t])), [tags])
  const title = viewTitle(view, notebooks, tags)
  const inTrash = view.type === 'trash'
  const multi = selectedIds.length > 1
  const hasQuery = search.trim().length > 0
  const canSearchGlobally = view.type !== 'all' && view.type !== 'templates' && view.type !== 'trash'
  const suggestions = useMemo(() => {
    if (!hasQuery) return []
    const parts = search.trim().split(/\s+/)
    const last = parts[parts.length - 1] ?? ''
    if (last.includes(':')) return []
    return ['book:', 'tag:', 'status:', 'title:', 'body:'].filter((s) => !search.includes(s))
  }, [search, hasQuery])

  const liveNotes = notes.filter((n) => !n.deletedAt && !n.isTemplate)
  const trashNotes = notes.filter((n) => n.deletedAt !== null && !n.isTemplate)

  const applySuggestion = (prefix: string): void => {
    const trimmed = search.replace(/\s*$/, '')
    useStore.getState().setSearch(trimmed ? `${trimmed} ${prefix}` : prefix)
    inputRef.current?.focus()
  }

  const onSearchKeyDown = (e: React.KeyboardEvent<HTMLInputElement>): void => {
    if (e.key === 'Escape') {
      e.preventDefault()
      if (search) useStore.getState().setSearch('')
      else inputRef.current?.blur()
      return
    }
    if (e.key === 'Enter' || e.key === 'ArrowDown') {
      e.preventDefault()
      if (list.length > 0) {
        useStore.getState().selectNote(list[0].id)
        inputRef.current?.blur()
      }
    }
  }

  const clearSearch = (): void => {
    useStore.getState().setSearch('')
    inputRef.current?.focus()
  }

  const emptyState = (() => {
    if (list.length > 0) return null
    if (hasQuery) {
      return (
        <div className="list-empty">
          <Search size={22} />
          <div className="list-empty-title">No notes match your search</div>
          <div className="list-empty-text">
            {canSearchGlobally && !searchGlobal ? (
              <>
                You are only searching in <strong>{title}</strong>.
                <button
                  type="button"
                  className="link-btn"
                  onClick={() => useStore.getState().setSearchGlobal(true)}
                >
                  Search all notes instead
                </button>
              </>
            ) : (
              <>Try fewer words, or remove a qualifier such as <code>book:</code> or <code>tag:</code>.</>
            )}
          </div>
        </div>
      )
    }
    if (inTrash) {
      return (
        <div className="list-empty">
          <Trash2 size={22} />
          <div className="list-empty-title">Trash is empty</div>
          <div className="list-empty-text">Notes you move to Trash stay here until you delete them permanently.</div>
        </div>
      )
    }
    const hint =
      view.type === 'pinned'
        ? 'Pin important notes to keep them at the top of this list.'
        : view.type === 'tag'
          ? 'Add this tag to notes to collect them here.'
          : view.type === 'status'
            ? `Set a note’s status to “${STATUS_LABELS[(view as { type: 'status'; status: import('../types').NoteStatus }).status]}” to see it here.`
            : 'Create your first note in this notebook.'
    return (
      <div className="list-empty">
        <FileText size={22} />
        <div className="list-empty-title">No notes here yet</div>
        <div className="list-empty-text">{hint}</div>
        <button type="button" className="btn primary sm" onClick={() => useStore.getState().createNote()}>
          <SquarePen size={14} /> New Note
        </button>
      </div>
    )
  })()

  return (
    <section className="note-list" aria-label={`${title} note list`}>
      <header className="list-header drag-region">
        <div className="list-title" title={title}>
          {title}
        </div>
        <button
          type="button"
          className="icon-btn no-drag new-note-btn"
          title={`New note (${shortcutLabel('note:new') ?? '⌘N'})`}
          onClick={() => useStore.getState().createNote()}
        >
          <SquarePen size={17} />
        </button>
      </header>

      <div className="list-search-wrap">
        <div className={cx('list-search', hasQuery && 'has-query')}>
          <Search size={14} className="list-search-icon" />
          <input
            ref={inputRef}
            id="note-search-input"
            className="list-search-input"
            type="text"
            value={search}
            placeholder={inTrash ? 'Filter trash' : 'Filter'}
            spellCheck={false}
            autoComplete="off"
            aria-label="Filter notes"
            onChange={(e) => useStore.getState().setSearch(e.target.value)}
            onKeyDown={onSearchKeyDown}
          />
          {hasQuery && (
            <button type="button" className="list-search-clear" title="Clear filter (esc)" onClick={clearSearch}>
              <X size={13} />
            </button>
          )}
        </div>
        {canSearchGlobally && hasQuery && (
          <button
            type="button"
            className={cx('scope-chip', searchGlobal && 'is-global')}
            title={
              searchGlobal
                ? 'Showing matches from every notebook. Click to search only the current view.'
                : 'Searching only this view. Click to search all notes.'
            }
            onClick={() => useStore.getState().toggleSearchGlobal()}
          >
            {searchGlobal ? 'All notes' : title}
          </button>
        )}
        {hasQuery && suggestions.length > 0 && (
          <div className="search-hints">
            <span className="search-hints-label">Qualifiers</span>
            {suggestions.map((s) => (
              <button key={s} type="button" className="qualifier-chip" onClick={() => applySuggestion(s)}>
                {s}
              </button>
            ))}
          </div>
        )}
      </div>

      {multi && (
        <div className="bulk-bar">
          <span className="bulk-count">{selectedIds.length} selected</span>
          {inTrash ? (
            <>
              <button
                type="button"
                className="btn ghost sm"
                onClick={() => useStore.getState().restoreNotes(selectedIds)}
              >
                <RotateCcw size={13} /> Restore
              </button>
              <button
                type="button"
                className="btn ghost sm danger"
                onClick={() => useStore.getState().openDialog({ kind: 'confirm-delete-forever', ids: selectedIds })}
              >
                <Trash2 size={13} /> Delete…
              </button>
            </>
          ) : (
            <>
              <button
                type="button"
                className="btn ghost sm"
                onClick={() =>
                  useStore.getState().openDialog({
                    kind: 'move-notes',
                    ids: selectedIds.filter((id) => liveNotes.some((n) => n.id === id)),
                    mode: 'move'
                  })
                }
              >
                <FolderInput size={13} /> Move
              </button>
              <button
                type="button"
                className="btn ghost sm danger"
                onClick={() => useStore.getState().trashNotes(selectedIds)}
              >
                <Trash2 size={13} /> Trash
              </button>
            </>
          )}
          <button
            type="button"
            className="icon-btn sm"
            title="Clear selection (esc)"
            onClick={() => useStore.getState().clearSelection()}
          >
            <X size={13} />
          </button>
        </div>
      )}

      {inTrash && trashNotes.length > 0 && !multi && (
        <div className="trash-toolbar">
          <span>{trashNotes.length} in Trash</span>
          <button
            type="button"
            className="text-btn danger"
            onClick={() => useStore.getState().openDialog({ kind: 'confirm-empty-trash' })}
          >
            Empty Trash…
          </button>
        </div>
      )}

      <div
        className="list-scroll"
        role="listbox"
        aria-multiselectable="true"
        aria-label={title}
        onContextMenu={(e) => {
          // Right-clicking empty space clears nothing; just suppress the browser menu.
          if ((e.target as HTMLElement).closest('.note-item')) return
          e.preventDefault()
        }}
      >
        {list.map((note) => (
          <NoteListItem
            key={note.id}
            note={note}
            notebooks={notebooks}
            tagsById={tagsById}
            selected={selectedIds.includes(note.id)}
            active={selectedNoteId === note.id}
            multi={multi}
            terms={terms}
            inTrash={inTrash}
          />
        ))}
        {emptyState}
      </div>

      <footer className="list-footer">
        <span>
          {inTrash ? `${trashNotes.length} in Trash` : `${list.length} ${list.length === 1 ? 'note' : 'notes'}`}
          {hasQuery && canSearchGlobally && searchGlobal ? ' · all notebooks' : ''}
        </span>
        <span className="list-footer-hint">
          <Star size={11} /> pinned on top
        </span>
      </footer>
    </section>
  )
}
