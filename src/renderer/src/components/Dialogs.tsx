import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import {
  AlertTriangle,
  Check,
  Database,
  FolderInput,
  FolderPlus,
  Hash,
  Pencil,
  RotateCcw,
  Trash2,
  X
} from 'lucide-react'
import { useStore } from '../store/useStore'
import { NOTEBOOK_ICONS, NotebookIcon, cx } from './ui'
import { TAG_COLORS } from '../data/themes'
import { flattenNotebooks, notebookPath, notebookPathLabel, notebookTreeIds } from '../lib/notebooks'
import { titleOrUntitled } from '../lib/text'
import type { DialogState, Note } from '../types'

interface DialogShellProps {
  title: string
  subtitle?: string
  icon?: ReactNode
  tone?: 'default' | 'danger'
  children?: ReactNode
  submitLabel: string
  cancelLabel?: string
  submitDisabled?: boolean
  onSubmit: () => void
  autoFocus?: 'cancel' | 'primary' | 'none'
  wide?: boolean
  kind: DialogState['kind']
}

function DialogShell({
  title,
  subtitle,
  icon,
  tone = 'default',
  children,
  submitLabel,
  cancelLabel = 'Cancel',
  submitDisabled = false,
  onSubmit,
  autoFocus = 'cancel',
  wide = false,
  kind
}: DialogShellProps): ReactNode {
  const cardRef = useRef<HTMLFormElement>(null)
  const cancelRef = useRef<HTMLButtonElement>(null)
  const primaryRef = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.key === 'Escape') {
        e.preventDefault()
        e.stopPropagation()
        useStore.getState().closeDialog()
      }
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  }, [])

  useEffect(() => {
    if (autoFocus === 'cancel') cancelRef.current?.focus()
    else if (autoFocus === 'primary') primaryRef.current?.focus()
    else if (autoFocus === 'none') cardRef.current?.focus()
  }, [autoFocus])

  return (
    <div
      className="modal-overlay"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) useStore.getState().closeDialog()
      }}
    >
      <form
        ref={cardRef}
        className={cx('modal-card', wide && 'is-wide', tone === 'danger' && 'is-danger')}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        tabIndex={-1}
        data-dialog-kind={kind}
        onSubmit={(e) => {
          e.preventDefault()
          if (!submitDisabled) onSubmit()
        }}
        onKeyDown={(e) => {
          if (e.key !== 'Enter' || e.nativeEvent.isComposing) return
          const t = e.target as HTMLElement
          if (t.tagName === 'BUTTON' || t.tagName === 'TEXTAREA') return
          e.preventDefault()
          if (!submitDisabled) onSubmit()
        }}
      >
        <header className="modal-head">
          {icon && <div className={cx('modal-head-icon', tone === 'danger' && 'is-danger')}>{icon}</div>}
          <div className="modal-head-text">
            <div className="modal-title">{title}</div>
            {subtitle && <div className="modal-subtitle">{subtitle}</div>}
          </div>
          <button
            type="button"
            className="icon-btn modal-close"
            title="Close (esc)"
            aria-label="Close dialog"
            onClick={() => useStore.getState().closeDialog()}
          >
            <X size={17} />
          </button>
        </header>

        {children && <div className="modal-body">{children}</div>}

        <footer className="modal-foot">
          <button ref={cancelRef} type="button" className="btn" onClick={() => useStore.getState().closeDialog()}>
            {cancelLabel}
          </button>
          <button
            ref={primaryRef}
            type="submit"
            className={cx('btn', tone === 'danger' ? 'danger-solid' : 'primary')}
            disabled={submitDisabled}
          >
            {submitLabel}
          </button>
        </footer>
      </form>
    </div>
  )
}

/* ------------------------------------------------------------------ */
/* Notebooks                                                           */
/* ------------------------------------------------------------------ */

function IconPicker({ value, onChange }: { value: string; onChange: (icon: string) => void }): ReactNode {
  const icons = Object.keys(NOTEBOOK_ICONS)
  return (
    <div className="icon-grid" role="radiogroup" aria-label="Notebook icon">
      {icons.map((name) => (
        <button
          key={name}
          type="button"
          role="radio"
          aria-checked={value === name}
          aria-label={name.replace(/-/g, ' ')}
          title={name.replace(/-/g, ' ')}
          className={cx('icon-choice', value === name && 'is-active')}
          onClick={() => onChange(name)}
        >
          <NotebookIcon name={name} size={17} />
        </button>
      ))}
    </div>
  )
}

function NewNotebookDialog({ parentId }: { parentId: string | null }): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const [name, setName] = useState('')
  const [icon, setIcon] = useState('notebook')
  const inputRef = useRef<HTMLInputElement>(null)
  const parent = parentId ? notebooks.find((b) => b.id === parentId) : null
  const parentLabel = parent ? notebookPath(notebooks, parent.id).map((p) => p.name).join(' / ') : null

  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  const submit = (): void => {
    const clean = name.trim()
    if (!clean) return
    useStore.getState().createNotebook({ name: clean, parentId: parent?.id ?? null, icon })
    useStore.getState().closeDialog()
  }

  return (
    <DialogShell
      kind="new-notebook"
      title="New Notebook"
      subtitle={parentLabel ? `Inside ${parentLabel}` : 'At the top level of your sidebar'}
      icon={<FolderPlus size={17} />}
      submitLabel="Create Notebook"
      submitDisabled={!name.trim()}
      onSubmit={submit}
      autoFocus="none"
    >
      <label className="field">
        <span className="field-label">Name</span>
        <div className="name-with-icon">
          <span className="name-icon-preview">
            <NotebookIcon name={icon} size={17} />
          </span>
          <input
            ref={inputRef}
            className="text-input"
            type="text"
            value={name}
            placeholder="e.g. Reading list"
            spellCheck={false}
            autoComplete="off"
            maxLength={60}
            onChange={(e) => setName(e.target.value)}
          />
        </div>
      </label>
      <div className="field">
        <span className="field-label">Icon</span>
        <IconPicker value={icon} onChange={setIcon} />
      </div>
    </DialogShell>
  )
}

function RenameNotebookDialog({ id }: { id: string }): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const nb = notebooks.find((b) => b.id === id)
  const [name, setName] = useState(nb?.name ?? '')
  const [icon, setIcon] = useState(nb?.icon ?? 'notebook')
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    inputRef.current?.focus()
    inputRef.current?.select()
  }, [])

  if (!nb) return null

  const submit = (): void => {
    const clean = name.trim()
    if (!clean) return
    const s = useStore.getState()
    if (clean !== nb.name) s.renameNotebook(nb.id, clean)
    if (icon !== nb.icon) s.setNotebookIcon(nb.id, icon)
    s.closeDialog()
  }

  return (
    <DialogShell
      kind="rename-notebook"
      title="Rename Notebook"
      icon={<Pencil size={16} />}
      submitLabel="Save Changes"
      submitDisabled={!name.trim()}
      onSubmit={submit}
      autoFocus="none"
    >
      <label className="field">
        <span className="field-label">Name</span>
        <div className="name-with-icon">
          <span className="name-icon-preview">
            <NotebookIcon name={icon} size={17} />
          </span>
          <input
            ref={inputRef}
            className="text-input"
            type="text"
            value={name}
            spellCheck={false}
            autoComplete="off"
            maxLength={60}
            onChange={(e) => setName(e.target.value)}
          />
        </div>
      </label>
      <div className="field">
        <span className="field-label">Icon</span>
        <IconPicker value={icon} onChange={setIcon} />
      </div>
    </DialogShell>
  )
}

function DeleteNotebookDialog({ id }: { id: string }): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const notes = useStore((s) => s.notes)
  const nb = notebooks.find((b) => b.id === id)

  const detail = useMemo(() => {
    if (!nb) return null
    const ids = notebookTreeIds(notebooks, id)
    const childCount = ids.size - 1
    const noteCount = notes.filter((n) => !n.isTemplate && ids.has(n.bookId)).length
    const templateCount = notes.filter((n) => n.isTemplate && ids.has(n.bookId)).length
    const parent = nb.parentId ? notebooks.find((b) => b.id === nb.parentId) : null
    const fallback = parent ?? notebooks.find((b) => b.id !== id && b.parentId === null)
    return { childCount, noteCount, templateCount, fallbackName: fallback?.name ?? null }
  }, [nb, notebooks, notes, id])

  if (!nb || !detail) return null

  const submit = (): void => {
    useStore.getState().deleteNotebook(nb.id)
    useStore.getState().closeDialog()
  }

  return (
    <DialogShell
      kind="delete-notebook"
      title={`Delete “${nb.name}”?`}
      icon={<Trash2 size={17} />}
      tone="danger"
      submitLabel="Delete Notebook"
      onSubmit={submit}
      autoFocus="cancel"
    >
      <p className="modal-text">
        {detail.childCount > 0 ? (
          <>
            This also deletes <strong>{detail.childCount}</strong> nested {detail.childCount === 1 ? 'notebook' : 'notebooks'}.{' '}
          </>
        ) : null}
        {detail.noteCount > 0 ? (
          <>
            Its <strong>{detail.noteCount}</strong> {detail.noteCount === 1 ? 'note' : 'notes'} will not be deleted — they move to{' '}
            <strong>{detail.fallbackName}</strong>.
          </>
        ) : (
          <>The notebook is empty, so no notes are affected.</>
        )}
        {detail.templateCount > 0 && (
          <> {detail.templateCount} custom {detail.templateCount === 1 ? 'template' : 'templates'} will move to the default notebook.</>
        )}
      </p>
    </DialogShell>
  )
}

/* ------------------------------------------------------------------ */
/* Tags                                                                */
/* ------------------------------------------------------------------ */

function ColorPicker({ value, onChange }: { value: string; onChange: (color: string) => void }): ReactNode {
  return (
    <div className="color-grid" role="radiogroup" aria-label="Tag color">
      {TAG_COLORS.map((c) => (
        <button
          key={c.value}
          type="button"
          role="radio"
          aria-checked={value === c.value}
          aria-label={c.name}
          title={c.name}
          className={cx('color-choice', value === c.value && 'is-active')}
          style={{ background: c.value }}
          onClick={() => onChange(c.value)}
        >
          {value === c.value && <Check size={14} strokeWidth={3} />}
        </button>
      ))}
    </div>
  )
}

function NewTagDialog(): ReactNode {
  const tags = useStore((s) => s.tags)
  const [name, setName] = useState('')
  const [color, setColor] = useState(TAG_COLORS[tags.length % TAG_COLORS.length]?.value ?? TAG_COLORS[0].value)
  const [error, setError] = useState<string | null>(null)
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  const clean = name.trim().replace(/^#+/, '')
  const submit = (): void => {
    if (!clean) return
    if (tags.some((t) => t.name.toLowerCase() === clean.toLowerCase())) {
      setError('A tag with that name already exists.')
      return
    }
    const id = useStore.getState().createTag(clean, color)
    if (id) {
      const s = useStore.getState()
      s.closeDialog()
      s.setView({ type: 'tag', id })
      s.pushToast(`Tag “${clean}” created`, { kind: 'success', duration: 1800 })
    }
  }

  return (
    <DialogShell
      kind="new-tag"
      title="New Tag"
      icon={<Hash size={16} />}
      submitLabel="Create Tag"
      submitDisabled={!clean}
      onSubmit={submit}
      autoFocus="none"
    >
      <label className="field">
        <span className="field-label">Name</span>
        <div className="name-with-icon">
          <span className="name-icon-preview">
            <span className="tag-dot lg" style={{ background: color }} />
          </span>
          <input
            ref={inputRef}
            className={cx('text-input', error && 'has-error')}
            type="text"
            value={name}
            placeholder="e.g. research"
            spellCheck={false}
            autoComplete="off"
            maxLength={40}
            onChange={(e) => {
              setName(e.target.value)
              if (error) setError(null)
            }}
          />
        </div>
        {error && <span className="field-error">{error}</span>}
      </label>
      <div className="field">
        <span className="field-label">Color</span>
        <ColorPicker value={color} onChange={setColor} />
      </div>
    </DialogShell>
  )
}

function RenameTagDialog({ id }: { id: string }): ReactNode {
  const tags = useStore((s) => s.tags)
  const tag = tags.find((t) => t.id === id)
  const [name, setName] = useState(tag?.name ?? '')
  const [color, setColor] = useState(tag?.color ?? TAG_COLORS[0].value)
  const [error, setError] = useState<string | null>(null)
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    inputRef.current?.focus()
    inputRef.current?.select()
  }, [])

  if (!tag) return null

  const clean = name.trim().replace(/^#+/, '')
  const submit = (): void => {
    if (!clean) return
    if (tags.some((t) => t.id !== tag.id && t.name.toLowerCase() === clean.toLowerCase())) {
      setError('A tag with that name already exists.')
      return
    }
    const s = useStore.getState()
    s.renameTag(tag.id, clean)
    if (color !== tag.color) s.setTagColor(tag.id, color)
    s.closeDialog()
  }

  return (
    <DialogShell
      kind="rename-tag"
      title="Edit Tag"
      icon={<Pencil size={16} />}
      submitLabel="Save Changes"
      submitDisabled={!clean}
      onSubmit={submit}
      autoFocus="none"
    >
      <label className="field">
        <span className="field-label">Name</span>
        <div className="name-with-icon">
          <span className="name-icon-preview">
            <span className="tag-dot lg" style={{ background: color }} />
          </span>
          <input
            ref={inputRef}
            className={cx('text-input', error && 'has-error')}
            type="text"
            value={name}
            spellCheck={false}
            autoComplete="off"
            maxLength={40}
            onChange={(e) => {
              setName(e.target.value)
              if (error) setError(null)
            }}
          />
        </div>
        {error && <span className="field-error">{error}</span>}
      </label>
      <div className="field">
        <span className="field-label">Color</span>
        <ColorPicker value={color} onChange={setColor} />
      </div>
    </DialogShell>
  )
}

function DeleteTagDialog({ id }: { id: string }): ReactNode {
  const tags = useStore((s) => s.tags)
  const notes = useStore((s) => s.notes)
  const tag = tags.find((t) => t.id === id)
  if (!tag) return null
  const count = notes.filter((n) => !n.isTemplate && n.tags.includes(id)).length

  const submit = (): void => {
    useStore.getState().deleteTag(tag.id)
    useStore.getState().closeDialog()
  }

  return (
    <DialogShell
      kind="delete-tag"
      title={`Delete tag “${tag.name}”?`}
      icon={<Trash2 size={17} />}
      tone="danger"
      submitLabel="Delete Tag"
      onSubmit={submit}
      autoFocus="cancel"
    >
      <p className="modal-text">
        The tag is removed from {count === 0 ? 'all notes (it is not used on any note right now)' : <><strong>{count}</strong> {count === 1 ? 'note' : 'notes'}</>}. The notes
        themselves are kept.
      </p>
    </DialogShell>
  )
}

/* ------------------------------------------------------------------ */
/* Trash & destructive actions                                         */
/* ------------------------------------------------------------------ */

function EmptyTrashDialog(): ReactNode {
  const notes = useStore((s) => s.notes)
  const trashed = notes.filter((n) => n.deletedAt !== null && !n.isTemplate)

  const submit = (): void => {
    useStore.getState().emptyTrash()
    useStore.getState().closeDialog()
  }

  return (
    <DialogShell
      kind="confirm-empty-trash"
      title="Empty Trash?"
      icon={<Trash2 size={17} />}
      tone="danger"
      submitLabel={trashed.length > 0 ? `Delete ${trashed.length} ${trashed.length === 1 ? 'Note' : 'Notes'}` : 'Empty Trash'}
      submitDisabled={trashed.length === 0}
      onSubmit={submit}
      autoFocus="cancel"
    >
      <p className="modal-text">
        {trashed.length > 0 ? (
          <>
            <strong>{trashed.length}</strong> {trashed.length === 1 ? 'note' : 'notes'} in Trash will be deleted permanently. This cannot be
            undone.
          </>
        ) : (
          'Trash is already empty.'
        )}
      </p>
    </DialogShell>
  )
}

function DeleteForeverDialog({ ids }: { ids: string[] }): ReactNode {
  const notes = useStore((s) => s.notes)
  const targets = notes.filter((n) => ids.includes(n.id))
  const count = targets.length

  const submit = (): void => {
    useStore.getState().deleteNotesForever(targets.map((n) => n.id))
    useStore.getState().closeDialog()
  }

  return (
    <DialogShell
      kind="confirm-delete-forever"
      title={count === 1 ? 'Delete Note Permanently?' : `Delete ${count} Notes Permanently?`}
      icon={<AlertTriangle size={17} />}
      tone="danger"
      submitLabel={count === 1 ? 'Delete Permanently' : `Delete ${count} Notes`}
      submitDisabled={count === 0}
      onSubmit={submit}
      autoFocus="cancel"
    >
      <p className="modal-text">
        {count === 1 ? (
          <>
            “<strong>{titleOrUntitled(targets[0])}</strong>” will be gone for good. This cannot be undone.
          </>
        ) : (
          <>These {count} notes will be gone for good. This cannot be undone.</>
        )}
      </p>
      {count > 1 && (
        <ul className="modal-note-list">
          {targets.slice(0, 6).map((n) => (
            <li key={n.id}>{titleOrUntitled(n)}</li>
          ))}
          {count > 6 && <li className="is-more">…and {count - 6} more</li>}
        </ul>
      )}
    </DialogShell>
  )
}

function ResetDemoDialog(): ReactNode {
  const submit = (): void => {
    useStore.getState().resetToDemo()
    useStore.getState().closeDialog()
  }
  return (
    <DialogShell
      kind="confirm-reset-demo"
      title="Reset Workspace to Demo Content?"
      icon={<RotateCcw size={17} />}
      tone="danger"
      submitLabel="Reset Workspace"
      onSubmit={submit}
      autoFocus="cancel"
    >
      <p className="modal-text">
        Every notebook, tag, note and custom template in this workspace will be replaced by the original sample content. Your preferences
        are reset too. This cannot be undone.
      </p>
      <p className="modal-hint">
        Want a safety net first? Cancel and use <strong>Export Backup…</strong> in Preferences → Data.
      </p>
    </DialogShell>
  )
}

/* ------------------------------------------------------------------ */
/* Backup                                                              */
/* ------------------------------------------------------------------ */

function ImportBackupDialog({ data, path }: { data: Extract<DialogState, { kind: 'confirm-import-backup' }>['data']; path: string }): ReactNode {
  const live = data.notes.filter((n) => !n.deletedAt && !n.isTemplate).length
  const templates = data.notes.filter((n) => n.isTemplate && !n.deletedAt).length
  const trashed = data.notes.filter((n) => n.deletedAt !== null && !n.isTemplate).length

  const submit = (): void => {
    const s = useStore.getState()
    s.importBackup(data)
    s.closeDialog()
  }

  return (
    <DialogShell
      kind="confirm-import-backup"
      title="Restore This Backup?"
      icon={<Database size={17} />}
      tone="danger"
      submitLabel="Restore Backup"
      onSubmit={submit}
      autoFocus="cancel"
      wide
    >
      <p className="modal-text">
        This replaces everything currently in your workspace — notebooks, tags, notes, templates and preferences — with the contents of:
      </p>
      <div className="backup-file" title={path}>
        {path}
      </div>
      <div className="backup-stats">
        <div>
          <strong>{live}</strong> notes
        </div>
        <div>
          <strong>{templates}</strong> templates
        </div>
        <div>
          <strong>{trashed}</strong> in Trash
        </div>
        <div>
          <strong>{data.notebooks.length}</strong> notebooks
        </div>
        <div>
          <strong>{data.tags.length}</strong> tags
        </div>
      </div>
      <p className="modal-hint">A backup of your current data file is kept automatically as data.backup.json in the data folder before it is overwritten.</p>
    </DialogShell>
  )
}

/* ------------------------------------------------------------------ */
/* Move / restore notes                                                */
/* ------------------------------------------------------------------ */

function summarizeTitles(notes: Note[]): string {
  const names = notes.slice(0, 3).map((n) => `“${titleOrUntitled(n)}”`)
  if (notes.length <= 3) return names.join(', ')
  return `${names.join(', ')} and ${notes.length - 3} more`
}

function MoveNotesDialog({ ids, mode }: { ids: string[]; mode: 'move' | 'restore' }): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const notes = useStore((s) => s.notes)
  const settings = useStore((s) => s.settings)
  const flat = useMemo(() => flattenNotebooks(notebooks), [notebooks])
  const targets = useMemo(() => {
    const out: Note[] = []
    for (const id of ids) {
      const n = notes.find((x) => x.id === id)
      if (!n || n.isTemplate) continue
      if (mode === 'move' ? n.deletedAt === null : n.deletedAt !== null) out.push(n)
    }
    return out
  }, [ids, notes, mode])

  const initialTarget = (): string => {
    const first = targets[0]
    if (mode === 'restore' && first?.trashedFromBookId && notebooks.some((b) => b.id === first.trashedFromBookId)) {
      return first.trashedFromBookId
    }
    if (first && notebooks.some((b) => b.id === first.bookId)) return first.bookId
    if (notebooks.some((b) => b.id === settings.lastBookId)) return settings.lastBookId
    return flat[0]?.notebook.id ?? ''
  }
  const [target, setTarget] = useState(initialTarget)

  const count = targets.length
  const submit = (): void => {
    if (!target || count === 0) return
    const s = useStore.getState()
    if (mode === 'move') s.moveNotesToBook(targets.map((n) => n.id), target)
    else s.restoreNotes(targets.map((n) => n.id), target)
    s.closeDialog()
  }

  const targetName = notebooks.find((b) => b.id === target)?.name ?? 'notebook'
  const submitLabel =
    count === 0
      ? 'Nothing to Do'
      : mode === 'move'
        ? count === 1
          ? 'Move Note'
          : `Move ${count} Notes`
        : count === 1
          ? 'Restore Note'
          : `Restore ${count} Notes`

  return (
    <DialogShell
      kind="move-notes"
      title={mode === 'move' ? (count === 1 ? 'Move Note to Notebook' : `Move ${count} Notes`) : count === 1 ? 'Restore Note to Notebook' : `Restore ${count} Notes`}
      subtitle={count > 0 ? `Choose a destination for ${summarizeTitles(targets)}.` : 'None of the selected notes can be moved anymore.'}
      icon={<FolderInput size={17} />}
      submitLabel={submitLabel}
      submitDisabled={count === 0 || !target}
      onSubmit={submit}
      autoFocus="none"
    >
      <div className="book-pick-list" role="radiogroup" aria-label="Destination notebook">
        {flat.map(({ notebook, depth }) => {
          const selected = target === notebook.id
          return (
            <label
              key={notebook.id}
              className={cx('book-pick', selected && 'is-selected')}
              style={{ paddingLeft: 12 + depth * 18 }}
            >
              <input
                type="radio"
                name="destination-notebook"
                value={notebook.id}
                checked={selected}
                onChange={() => setTarget(notebook.id)}
              />
              <NotebookIcon name={notebook.icon} size={15} />
              <span className="book-pick-name">{notebook.name}</span>
              {depth > 0 && <span className="book-pick-path">{notebookPath(notebooks, notebook.id).slice(0, -1).map((p) => p.name).join(' / ')}</span>}
              {selected && <Check size={14} className="book-pick-check" />}
            </label>
          )
        })}
      </div>
      {mode === 'move' && target && targetName && (
        <p className="modal-hint">
          The notes will be filed under <strong>{notebookPathLabel(notebooks, target)}</strong>.
        </p>
      )}
    </DialogShell>
  )
}

/* ------------------------------------------------------------------ */

function DialogFor({ state }: { state: DialogState }): ReactNode {
  switch (state.kind) {
    case 'new-notebook':
      return <NewNotebookDialog parentId={state.parentId} />
    case 'rename-notebook':
      return <RenameNotebookDialog id={state.id} />
    case 'delete-notebook':
      return <DeleteNotebookDialog id={state.id} />
    case 'new-tag':
      return <NewTagDialog />
    case 'rename-tag':
      return <RenameTagDialog id={state.id} />
    case 'delete-tag':
      return <DeleteTagDialog id={state.id} />
    case 'confirm-empty-trash':
      return <EmptyTrashDialog />
    case 'confirm-delete-forever':
      return <DeleteForeverDialog ids={state.ids} />
    case 'confirm-import-backup':
      return <ImportBackupDialog data={state.data} path={state.path} />
    case 'confirm-reset-demo':
      return <ResetDemoDialog />
    case 'move-notes':
      return <MoveNotesDialog ids={state.ids} mode={state.mode} />
    default:
      return null
  }
}

/** Modal dialogs for notebooks, tags, trash confirmations, backups and moving notes. */
export function Dialogs(): ReactNode {
  const dialog = useStore((s) => s.dialog)
  if (!dialog) return null
  return createPortal(<DialogFor state={dialog} />, document.body)
}
