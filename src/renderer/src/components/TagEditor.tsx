import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { Plus, X } from 'lucide-react'
import { useStore } from '../store/useStore'
import { TAG_COLORS } from '../data/themes'
import { cx } from './ui'
import type { MenuItemDef, Note, Tag } from '../types'

/**
 * Tag chips with remove buttons plus an inline "add tag" popover that suggests existing tags
 * and offers inline creation. Used by the note editor and the custom-template editor.
 */
export function TagEditor({ note, compact = false }: { note: Note; compact?: boolean }): ReactNode {
  const tags = useStore((s) => s.tags)
  const [open, setOpen] = useState(false)
  const [value, setValue] = useState('')
  const [activeIdx, setActiveIdx] = useState(0)
  const popRef = useRef<HTMLDivElement>(null)
  const inputRef = useRef<HTMLInputElement>(null)

  const attached = note.tags
    .map((id) => tags.find((t) => t.id === id))
    .filter((t): t is Tag => Boolean(t))

  const query = value.trim().replace(/^#+/, '')
  const suggestions = useMemo(() => {
    const pool = tags.filter((t) => !note.tags.includes(t.id))
    if (!query) return pool.slice(0, 8)
    const q = query.toLowerCase()
    return pool.filter((t) => t.name.toLowerCase().includes(q)).slice(0, 8)
  }, [tags, note.tags, query])

  const exactExists = tags.some((t) => t.name.toLowerCase() === query.toLowerCase())
  const attachedHasQuery = attached.some((t) => t.name.toLowerCase() === query.toLowerCase())
  const canCreate = query.length > 0 && !exactExists

  useEffect(() => {
    if (!open) return
    const onDown = (e: MouseEvent): void => {
      if (popRef.current && !popRef.current.contains(e.target as Node)) {
        setOpen(false)
        setValue('')
      }
    }
    window.addEventListener('mousedown', onDown)
    inputRef.current?.focus()
    return () => window.removeEventListener('mousedown', onDown)
  }, [open])

  useEffect(() => {
    setActiveIdx(0)
  }, [value, open])

  const commit = (nameOrId: string): void => {
    const raw = nameOrId.trim()
    if (!raw) return
    useStore.getState().addTagToNote(note.id, raw)
    setValue('')
    setOpen(false)
  }

  const createWithColor = (color: string): void => {
    if (!query) return
    const id = useStore.getState().createTag(query, color)
    if (id) {
      useStore.getState().addTagToNote(note.id, id)
      useStore.getState().pushToast(`Tag “${query}” created`, { kind: 'success', duration: 1800 })
    }
    setValue('')
    setOpen(false)
  }

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>): void => {
    if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      setOpen(false)
      setValue('')
      return
    }
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      const max = suggestions.length + (canCreate ? 1 : 0) - 1
      setActiveIdx((i) => Math.min(Math.max(0, max), i + 1))
      return
    }
    if (e.key === 'ArrowUp') {
      e.preventDefault()
      setActiveIdx((i) => Math.max(0, i - 1))
      return
    }
    if (e.key === 'Enter') {
      e.preventDefault()
      if (activeIdx < suggestions.length) {
        const t = suggestions[activeIdx]
        if (t) commit(t.id)
      } else if (canCreate) {
        commit(query)
      } else if (query) {
        commit(query)
      }
    }
  }

  const openCreateDialog = (): void => {
    setOpen(false)
    setValue('')
    useStore.getState().openDialog({ kind: 'new-tag' })
  }

  return (
    <div className={cx('tag-editor', compact && 'is-compact')} ref={popRef}>
      {attached.map((tag) => (
        <span key={tag.id} className="tag-chip" style={{ background: tag.color }} title={`#${tag.name}`}>
          <span className="tag-chip-label">{tag.name}</span>
          <button
            type="button"
            className="tag-chip-remove"
            aria-label={`Remove tag ${tag.name}`}
            title={`Remove #${tag.name}`}
            onClick={() => useStore.getState().removeTagFromNote(note.id, tag.id)}
          >
            <X size={11} />
          </button>
        </span>
      ))}
      <button
        type="button"
        className="meta-btn tag-add-btn"
        title="Add tag"
        onClick={() => {
          setOpen((v) => !v)
          setValue('')
        }}
      >
        <Plus size={13} />
        {attached.length === 0 && <span>Tag</span>}
      </button>
      {open && (
        <div className="tag-popover" role="dialog" aria-label="Add tag">
          <input
            ref={inputRef}
            className="tag-popover-input"
            type="text"
            value={value}
            placeholder="Find or create a tag…"
            spellCheck={false}
            onChange={(e) => setValue(e.target.value)}
            onKeyDown={onKeyDown}
          />
          <div className="tag-popover-list">
            {suggestions.map((t, i) => (
              <button
                key={t.id}
                type="button"
                className={cx('tag-popover-item', i === activeIdx && 'is-active')}
                onMouseEnter={() => setActiveIdx(i)}
                onClick={() => commit(t.id)}
              >
                <span className="tag-dot" style={{ background: t.color }} />
                <span className="tag-popover-name">{t.name}</span>
              </button>
            ))}
            {suggestions.length === 0 && !canCreate && (
              <div className="tag-popover-empty">{query ? 'Tag already added' : 'No more tags — type to create one'}</div>
            )}
            {canCreate && (
              <button
                type="button"
                className={cx('tag-popover-item is-create', activeIdx === suggestions.length && 'is-active')}
                onMouseEnter={() => setActiveIdx(suggestions.length)}
                onClick={() => commit(query)}
              >
                <Plus size={13} />
                <span className="tag-popover-name">
                  Create “{query}”{attachedHasQuery ? ' (new)' : ''}
                </span>
              </button>
            )}
            {canCreate && (
              <div className="tag-popover-colors">
                <span className="tag-popover-colors-label">Create with color</span>
                <div className="tag-popover-swatches">
                  {TAG_COLORS.map((c) => (
                    <button
                      key={c.value}
                      type="button"
                      className="color-dot-btn"
                      style={{ background: c.value }}
                      title={`${c.name} — create “${query}” with this color`}
                      onClick={() => createWithColor(c.value)}
                    />
                  ))}
                </div>
              </div>
            )}
          </div>
          <div className="tag-popover-footer">
            <button
              type="button"
              className="text-btn sm"
              onClick={(e) => {
                e.stopPropagation()
                openCreateDialog()
              }}
            >
              Manage tags…
            </button>
            <span className="tag-popover-hint">↵ add · esc close</span>
          </div>
        </div>
      )}
    </div>
  )
}

export function statusMenuItems(onPick: (status: Note['status']) => void, current: Note['status']): MenuItemDef[] {
  const items: MenuItemDef[] = [
    {
      label: 'No status',
      dotColor: 'transparent',
      checked: current === 'none',
      onClick: () => onPick('none')
    }
  ]
  for (const s of ['active', 'onHold', 'completed', 'dropped'] as const) {
    items.push({
      label: ({ active: 'Active', onHold: 'On Hold', completed: 'Completed', dropped: 'Dropped' } as const)[s],
      dotColor: `var(--status-${s})`,
      checked: current === s,
      onClick: () => onPick(s)
    })
  }
  return items
}
