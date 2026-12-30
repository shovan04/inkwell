import { useMemo, useRef, type ReactNode } from 'react'
import {
  Copy,
  FilePlus2,
  FileText,
  PencilLine,
  Plus,
  Search,
  Sparkles,
  SquarePen,
  Trash2,
  X
} from 'lucide-react'
import { useStore } from '../store/useStore'
import { TEMPLATE_CATEGORIES } from '../data/templates'
import { groupTemplates, listAllTemplates } from '../lib/templates'
import { NoteEditor } from './NoteEditor'
import { MarkdownPreview } from './MarkdownPreview'
import { TagEditor } from './TagEditor'
import { cx } from './ui'
import type { MenuItemDef, Note, TemplateEntry } from '../types'

function templateContextMenu(e: React.MouseEvent, entry: TemplateEntry): void {
  e.preventDefault()
  e.stopPropagation()
  const s = useStore.getState()
  const liveId = (() => {
    if (!s.selectedNoteId) return null
    const n = s.notes.find((x) => x.id === s.selectedNoteId)
    return n && !n.deletedAt && !n.isTemplate ? n.id : null
  })()
  const items: MenuItemDef[] = [
    {
      label: 'Create Note from Template',
      icon: FilePlus2,
      onClick: () => useStore.getState().createNoteFromTemplate(entry.key)
    },
    {
      label: 'Apply to Current Note',
      icon: SquarePen,
      disabled: !liveId,
      onClick: () => {
        if (!liveId) return
        const ok = useStore.getState().applyTemplate(liveId, entry.key)
        if (ok) {
          useStore.getState().selectNote(liveId)
          useStore.getState().pushToast(`Applied template “${entry.name}”`)
        }
      }
    }
  ]
  if (entry.kind === 'builtin') {
    items.push(
      { separator: true },
      {
        label: 'Customize (Save as Custom Template)…',
        icon: PencilLine,
        onClick: () => useStore.getState().forkBuiltinTemplate(entry.key)
      }
    )
  } else if (entry.noteId) {
    const noteId = entry.noteId
    items.push(
      { separator: true },
      {
        label: 'Duplicate Template',
        icon: Copy,
        onClick: () => useStore.getState().duplicateNote(noteId)
      },
      {
        label: 'Delete Template',
        icon: Trash2,
        danger: true,
        onClick: () => useStore.getState().deleteTemplate(noteId)
      }
    )
  }
  s.openMenu({ x: e.clientX, y: e.clientY, items })
}

export function TemplatesView(): ReactNode {
  const notes = useStore((s) => s.notes)
  const tags = useStore((s) => s.tags)
  const search = useStore((s) => s.search)
  const selectedKey = useStore((s) => s.selectedTemplateKey)
  const showLineNumbers = useStore((s) => s.settings.showLineNumbers)
  const lineWrapping = useStore((s) => s.settings.lineWrapping)
  const searchRef = useRef<HTMLInputElement>(null)

  const entries = useMemo(() => listAllTemplates(notes), [notes])
  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase()
    if (!q) return entries
    return entries.filter((t) => `${t.name} ${t.description} ${t.category}`.toLowerCase().includes(q))
  }, [entries, search])
  const groups = useMemo(() => groupTemplates(filtered, TEMPLATE_CATEGORIES), [filtered])
  const selected = entries.find((e) => e.key === selectedKey) ?? entries[0] ?? null

  const customNote: Note | null =
    selected?.kind === 'custom' && selected.noteId ? (notes.find((n) => n.id === selected.noteId && n.isTemplate) ?? null) : null

  const createTemplate = (): void => {
    useStore.getState().createNote({ asTemplate: true, title: '', body: '' })
  }

  const tagPillByName = (name: string): { color: string; text: string } => {
    const found = tags.find((t) => t.name.toLowerCase() === name.toLowerCase())
    return found ? { color: found.color, text: name } : { color: 'var(--text-3)', text: name }
  }

  return (
    <div className="templates-workspace">
      <section className="note-list templates-list" aria-label="Note templates list">
        <header className="list-header drag-region">
          <div className="list-title">Note Templates</div>
          <button
            type="button"
            className="icon-btn no-drag new-note-btn"
            title="New custom template"
            onClick={createTemplate}
          >
            <Plus size={18} />
          </button>
        </header>

        <div className="list-search-wrap">
          <div className={cx('list-search', search.trim() && 'has-query')}>
            <Search size={14} className="list-search-icon" />
            <input
              ref={searchRef}
              id="template-search-input"
              className="list-search-input"
              type="text"
              value={search}
              placeholder="Filter templates"
              spellCheck={false}
              autoComplete="off"
              aria-label="Filter templates"
              onChange={(e) => useStore.getState().setSearch(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Escape') {
                  e.preventDefault()
                  if (search) useStore.getState().setSearch('')
                  else e.currentTarget.blur()
                }
              }}
            />
            {search.trim() && (
              <button
                type="button"
                className="list-search-clear"
                title="Clear filter"
                onClick={() => {
                  useStore.getState().setSearch('')
                  searchRef.current?.focus()
                }}
              >
                <X size={13} />
              </button>
            )}
          </div>
        </div>

        <div className="list-scroll tpl-list-scroll" role="listbox" aria-label="Templates">
          {groups.map((group) => (
            <div key={group.category} className="tpl-group">
              <div className="tpl-group-label">{group.category}</div>
              {group.templates.map((entry) => {
                const active = selected?.key === entry.key
                return (
                  <div
                    key={entry.key}
                    className={cx('tpl-item', active && 'is-selected')}
                    role="option"
                    aria-selected={active}
                    onClick={() => useStore.getState().selectTemplate(entry.key)}
                    onDoubleClick={() => useStore.getState().createNoteFromTemplate(entry.key)}
                    onContextMenu={(e) => templateContextMenu(e, entry)}
                    title={`${entry.name} — double-click to create a note`}
                  >
                    <div className="note-item-title-row">
                      {entry.kind === 'custom' ? (
                        <FileText size={13} className="tpl-kind-icon custom" />
                      ) : (
                        <Sparkles size={13} className="tpl-kind-icon" />
                      )}
                      <span className="note-item-title">{entry.name}</span>
                    </div>
                    {entry.description && <div className="note-item-snippet">{entry.description}</div>}
                  </div>
                )
              })}
            </div>
          ))}
          {filtered.length === 0 && (
            <div className="list-empty">
              <Search size={22} />
              <div className="list-empty-title">No templates match</div>
              <div className="list-empty-text">Try a different word, or create a custom template with the + button.</div>
            </div>
          )}
        </div>

        <footer className="list-footer">
          <span>
            {filtered.length} {filtered.length === 1 ? 'template' : 'templates'}
          </span>
          <span className="list-footer-hint">double-click to use</span>
        </footer>
      </section>

      <section className="editor-pane template-detail" aria-label="Template detail">
        {!selected ? (
          <div className="editor-empty">
            <div className="editor-empty-icon">
              <FileText size={34} strokeWidth={1.4} />
            </div>
            <div className="editor-empty-title">No templates</div>
            <div className="editor-empty-text">Create a custom template to reuse structure and boilerplate across notes.</div>
            <div className="editor-empty-actions">
              <button type="button" className="btn primary" onClick={createTemplate}>
                <Plus size={14} /> New Custom Template
              </button>
            </div>
          </div>
        ) : (
          <>
            <header className="tpl-detail-head">
              <div className="tpl-title-row drag-region">
                {customNote ? (
                  <input
                    id="template-title-input"
                    className="editor-title-input tpl-title-input no-drag"
                    type="text"
                    value={customNote.title}
                    placeholder="Untitled template"
                    aria-label="Template name"
                    spellCheck={false}
                    autoComplete="off"
                    onChange={(e) => useStore.getState().updateNote(customNote.id, { title: e.target.value }, { touch: false })}
                    onKeyDown={(e) => {
                      if (e.key === 'Escape' || e.key === 'Enter') {
                        e.preventDefault()
                        e.currentTarget.blur()
                      }
                    }}
                  />
                ) : (
                  <h1 className="tpl-title">{selected.name}</h1>
                )}
              </div>

              <div className="tpl-meta-row no-drag">
                <span className={cx('tpl-badge', selected.kind === 'custom' && 'is-custom')}>
                  {selected.kind === 'custom' ? 'Custom template' : 'Built-in template'}
                </span>
                <span className="tpl-category">{selected.category}</span>
                {customNote ? (
                  <TagEditor note={customNote} compact />
                ) : (
                  selected.tags.map((name) => {
                    const pill = tagPillByName(name)
                    return (
                      <span key={name} className="tag-pill sm" style={{ background: pill.color }} title={`#${name}`}>
                        {name}
                      </span>
                    )
                  })
                )}
                {!customNote && selected.status !== 'none' && (
                  <span className="tpl-status">
                    <span className="status-dot" style={{ background: `var(--status-${selected.status})` }} />
                    default status
                  </span>
                )}
                <span className="flex-spacer" />
                <button
                  type="button"
                  className="btn primary sm"
                  title="Create a new note from this template"
                  onClick={() => useStore.getState().createNoteFromTemplate(selected.key)}
                >
                  <FilePlus2 size={14} /> Use Template
                </button>
                {selected.kind === 'builtin' ? (
                  <button
                    type="button"
                    className="btn sm"
                    title="Save an editable copy as a custom template"
                    onClick={() => useStore.getState().forkBuiltinTemplate(selected.key)}
                  >
                    <PencilLine size={13} /> Customize
                  </button>
                ) : (
                  <>
                    <button
                      type="button"
                      className="btn sm"
                      title="Duplicate this template"
                      onClick={() => customNote && useStore.getState().duplicateNote(customNote.id)}
                    >
                      <Copy size={13} /> Duplicate
                    </button>
                    <button
                      type="button"
                      className="btn ghost sm danger"
                      title="Delete this custom template"
                      onClick={() => customNote && useStore.getState().deleteTemplate(customNote.id)}
                    >
                      <Trash2 size={13} /> Delete
                    </button>
                  </>
                )}
              </div>
            </header>

            {selected.kind === 'builtin' && (
              <div className="tpl-note">
                <Sparkles size={13} />
                <span>
                  Built-in templates are read-only. Choose <strong>Use Template</strong> to create a note, or{' '}
                  <strong>Customize</strong> to save an editable copy. Placeholders like <code>{'{{date}}'}</code> and{' '}
                  <code>{'{{time}}'}</code> are filled in when the template is used.
                </span>
              </div>
            )}

            <div className="tpl-body">
              <div className="tpl-col tpl-source-col">
                <div className="tpl-col-head">
                  <span>Markdown</span>
                  {customNote ? <span className="tpl-col-hint">Edits save automatically</span> : <span className="tpl-col-hint">Read-only</span>}
                </div>
                <div className="tpl-col-body">
                  <NoteEditor
                    key={`tpl:${selected.key}:${showLineNumbers}:${lineWrapping}`}
                    noteId={customNote ? customNote.id : selected.id}
                    value={customNote ? customNote.body : selected.body}
                    editable={Boolean(customNote)}
                    registerAsActive={Boolean(customNote)}
                    onChange={(value) => {
                      if (customNote) useStore.getState().updateNote(customNote.id, { body: value }, { touch: false })
                    }}
                    lineNumbers={showLineNumbers}
                    lineWrapping={lineWrapping}
                    spellcheck={false}
                  />
                </div>
              </div>
              <div className="tpl-col tpl-preview-col">
                <div className="tpl-col-head">
                  <span>Preview</span>
                </div>
                <div className="tpl-col-body tpl-preview-body">
                  <MarkdownPreview
                    body={customNote ? customNote.body : selected.body}
                    noteId={customNote?.id}
                    interactive={Boolean(customNote)}
                  />
                </div>
              </div>
            </div>
          </>
        )}
      </section>
    </div>
  )
}
