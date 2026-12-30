import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { FilePlus2, FileText, LayoutTemplate, Search, Sparkles, SquarePen, X } from 'lucide-react'
import { useStore } from '../store/useStore'
import { TEMPLATE_CATEGORIES } from '../data/templates'
import { groupTemplates, listAllTemplates } from '../lib/templates'
import { fuzzyMatch } from '../lib/fuzzy'
import { formatKeyCombo, isMacPlatform } from '../lib/shortcuts'
import { stripMarkdown, titleOrUntitled } from '../lib/text'
import { MarkdownPreview } from './MarkdownPreview'
import { cx } from './ui'
import type { TemplateGroup } from '../lib/templates'
import type { Note, TemplateEntry } from '../types'

function buildGroups(entries: TemplateEntry[], recentKeys: string[], query: string): TemplateGroup[] {
  const q = query.trim()
  if (!q) {
    const recent: TemplateEntry[] = []
    for (const key of recentKeys) {
      const e = entries.find((x) => x.key === key)
      if (e && !recent.some((r) => r.key === e.key)) recent.push(e)
    }
    const recentSet = new Set(recent.map((e) => e.key))
    const rest = groupTemplates(
      entries.filter((e) => !recentSet.has(e.key)),
      TEMPLATE_CATEGORIES
    )
    return recent.length > 0 ? [{ category: 'Recent', templates: recent }, ...rest] : rest
  }
  const scored = entries
    .map((e) => {
      const a = fuzzyMatch(q, e.name)
      const b = fuzzyMatch(q, `${e.category} ${e.description}`)
      const score = a ? a.score + 12 : b ? b.score : null
      return score === null ? null : { e, score }
    })
    .filter((r): r is { e: TemplateEntry; score: number } => r !== null)
    .sort((a, b) => b.score - a.score)
  // Keep existing grouping order but only for matched templates (sorted by group).
  const matched = scored.map((r) => r.e)
  return groupTemplates(matched, TEMPLATE_CATEGORIES)
}

export function TemplatePicker(): ReactNode {
  const notes = useStore((s) => s.notes)
  const tags = useStore((s) => s.tags)
  const open = useStore((s) => s.templatePicker.open)
  const forNoteId = useStore((s) => s.templatePicker.forNoteId)
  const recent = useStore((s) => s.settings.recentTemplates)
  const isMac = isMacPlatform()

  const entries = useMemo(() => listAllTemplates(notes), [notes])
  const target: Note | null = useMemo(() => {
    if (!forNoteId) return null
    const n = notes.find((x) => x.id === forNoteId && !x.isTemplate && !x.deletedAt)
    return n ?? null
  }, [forNoteId, notes])

  const [query, setQuery] = useState('')
  const [selectedKey, setSelectedKey] = useState<string | null>(() => recent.find((k) => entries.some((e) => e.key === k)) ?? null)
  const inputRef = useRef<HTMLInputElement>(null)
  const listRef = useRef<HTMLDivElement>(null)

  const groups = useMemo(() => buildGroups(entries, recent, query), [entries, recent, query])
  const flat = useMemo(() => groups.flatMap((g) => g.templates), [groups])
  const selected = flat.find((e) => e.key === selectedKey) ?? flat[0] ?? null

  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  useEffect(() => {
    const el = listRef.current?.querySelector('.picker-item.is-active')
    el?.scrollIntoView({ block: 'nearest' })
  }, [selected?.key])

  const close = (): void => useStore.getState().closeTemplatePicker()

  const move = (dir: 1 | -1): void => {
    if (flat.length === 0) return
    const idx = selected ? flat.findIndex((e) => e.key === selected.key) : -1
    const next = flat[(idx + dir + flat.length) % flat.length]
    if (next) setSelectedKey(next.key)
  }

  const apply = (asNew: boolean): void => {
    if (!selected) return
    const s = useStore.getState()
    const key = selected.key
    if (asNew || !target) {
      s.createNoteFromTemplate(key)
      useStore.getState().closeTemplatePicker()
      return
    }
    const ok = s.applyTemplate(target.id, key)
    useStore.getState().closeTemplatePicker()
    if (ok) useStore.getState().pushToast(`Applied template “${selected.name}”`, { duration: 2200 })
  }

  const onKeyDown = (e: React.KeyboardEvent): void => {
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      move(1)
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      move(-1)
    } else if (e.key === 'Enter') {
      e.preventDefault()
      apply(isMac ? e.metaKey : e.ctrlKey)
    } else if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      close()
    }
  }

  const tagColor = (name: string): string => tags.find((t) => t.name.toLowerCase() === name.toLowerCase())?.color ?? 'var(--text-3)'
  const enterKbd = formatKeyCombo('Enter', isMac)
  const modEnterKbd = formatKeyCombo('Mod+Enter', isMac)
  const bodyNonEmpty = Boolean(target && target.body.trim().length > 0)
  const targetTitle = target ? titleOrUntitled(target) : ''

  if (!open) return null

  return (
    <div
      className="modal-overlay"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) close()
      }}
      onKeyDown={onKeyDown}
    >
      <div className="picker-card" role="dialog" aria-modal="true" aria-label="Use template">
        <div className="picker-head">
          <div className="picker-title">
            <LayoutTemplate size={16} />
            <span>Use Template</span>
          </div>
          <div className="picker-search">
            <Search size={14} />
            <input
              ref={inputRef}
              className="picker-search-input"
              type="text"
              value={query}
              placeholder="Search templates…"
              spellCheck={false}
              autoComplete="off"
              aria-label="Search templates"
              onChange={(e) => {
                setQuery(e.target.value)
                setSelectedKey(null)
              }}
            />
            {query && (
              <button
                type="button"
                className="icon-btn sm"
                title="Clear search"
                onClick={() => {
                  setQuery('')
                  setSelectedKey(null)
                  inputRef.current?.focus()
                }}
              >
                <X size={13} />
              </button>
            )}
          </div>
          <button type="button" className="icon-btn" title="Close (esc)" onClick={close}>
            <X size={17} />
          </button>
        </div>

        <div className="picker-body">
          <div className="picker-list" ref={listRef} role="listbox" aria-label="Templates">
            {groups.map((group) => (
              <div key={group.category}>
                <div className="picker-group-label">{group.category}</div>
                {group.templates.map((entry) => {
                  const active = selected?.key === entry.key
                  return (
                    <div
                      key={entry.key}
                      role="option"
                      aria-selected={active}
                      className={cx('picker-item', active && 'is-active')}
                      onMouseDown={(e) => e.preventDefault()}
                      onClick={() => {
                        setSelectedKey(entry.key)
                        inputRef.current?.focus()
                      }}
                      onDoubleClick={() => {
                        setSelectedKey(entry.key)
                        apply(false)
                      }}
                    >
                      <span className="picker-item-icon">
                        {entry.kind === 'custom' ? <FileText size={14} /> : <Sparkles size={14} />}
                      </span>
                      <span className="picker-item-main">
                        <span className="picker-item-name">{entry.name}</span>
                        <span className="picker-item-desc">{entry.description || stripMarkdown(entry.body).slice(0, 80) || 'Empty template'}</span>
                      </span>
                    </div>
                  )
                })}
              </div>
            ))}
            {flat.length === 0 && (
              <div className="picker-list-empty">
                <Search size={20} />
                <div>No templates match “{query.trim()}”</div>
              </div>
            )}
          </div>

          <div className="picker-preview">
            {selected ? (
              <>
                <div className="picker-preview-head">
                  <div className="picker-preview-title">{selected.name}</div>
                  <div className="picker-preview-meta">
                    <span className={cx('tpl-badge', selected.kind === 'custom' && 'is-custom')}>
                      {selected.kind === 'custom' ? 'Custom' : 'Built-in'}
                    </span>
                    <span className="tpl-category">{selected.category}</span>
                    {selected.tags.map((name) => (
                      <span key={name} className="tag-pill sm" style={{ background: tagColor(name) }}>
                        {name}
                      </span>
                    ))}
                  </div>
                  {selected.description && <div className="picker-preview-desc">{selected.description}</div>}
                </div>
                <div className="picker-preview-body">
                  <MarkdownPreview body={selected.body} interactive={false} />
                </div>
              </>
            ) : (
              <div className="picker-preview-empty">
                <LayoutTemplate size={26} strokeWidth={1.4} />
                <div>Select a template to preview it</div>
              </div>
            )}
          </div>
        </div>

        <div className="picker-footer">
          <div className="picker-footer-info">
            {bodyNonEmpty && target && (
              <div className="picker-warning">
                <strong>Heads up:</strong> applying will replace the body of “{targetTitle}”. Use {modEnterKbd} to create a new
                note instead.
              </div>
            )}
            {!bodyNonEmpty && target && <span className="picker-target">Applying to “{targetTitle}”</span>}
            {!target && <span className="picker-target">A new note will be created from the template</span>}
          </div>
          <div className="picker-actions">
            <button type="button" className="btn" onClick={close}>
              Cancel
            </button>
            {target && (
              <button
                type="button"
                className="btn"
                title="Apply this template to the open note"
                onClick={() => apply(false)}
              >
                <SquarePen size={14} /> Apply to This Note
                <kbd className="kbd">{enterKbd}</kbd>
              </button>
            )}
            <button
              type="button"
              className="btn primary"
              title="Create a new note from this template"
              onClick={() => apply(true)}
            >
              <FilePlus2 size={14} /> Create New Note
              <kbd className="kbd on-accent">{modEnterKbd}</kbd>
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}
