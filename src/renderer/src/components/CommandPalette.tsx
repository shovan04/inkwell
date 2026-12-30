import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { CheckSquare, Command as CommandGlyph, Hash, Search } from 'lucide-react'
import { useStore, type AppState } from '../store/useStore'
import { THEMES } from '../data/themes'
import { COMMANDS, runCommand, type AppCommand } from '../lib/commands'
import { countNotesInTree, flattenNotebooks } from '../lib/notebooks'
import { fuzzyMatch } from '../lib/fuzzy'
import { extractTOC, slugifyHeading } from '../lib/toc'
import { formatKeyCombo, isMacPlatform, shortcutLabel } from '../lib/shortcuts'
import { getActiveEditorView, revealLine } from '../lib/editorBridge'
import { HighlightMatches, NotebookIcon, ThemeSwatch, cx } from './ui'
import type { Note } from '../types'

type SourceKey = '>' | 'b' | 't' | '#' | 'h'
type ItemKind = 'source' | 'command' | 'notebook' | 'tag' | 'toc' | 'theme'

const SOURCE_KEYS: SourceKey[] = ['>', 'b', 't', '#', 'h']

const SOURCE_META: Record<SourceKey, { label: string; description: string; placeholder: string }> = {
  '>': { label: 'Commands', description: 'Run a command from anywhere in the app', placeholder: 'Search commands…' },
  b: { label: 'Notebooks', description: 'Open a notebook, use it as a workspace, or move a note into it', placeholder: 'Search notebooks…' },
  t: { label: 'Tags', description: 'Browse notes by tag, search with tag:, or tag the current note', placeholder: 'Search tags…' },
  '#': { label: 'Headings', description: 'Jump to a heading or task in the current note', placeholder: 'Jump to a heading…' },
  h: { label: 'Themes', description: 'Switch between dark and light themes', placeholder: 'Search themes…' }
}

interface PaletteItem {
  key: string
  kind: ItemKind
  title: string
  subtitle?: string
  indices?: number[]
  icon?: ReactNode
  right?: ReactNode
  indent?: number
  run: (mods: { mod: boolean; shift: boolean }) => void
}

interface Section {
  label: string
  items: PaletteItem[]
  best: number
  order: number
}

function isSourceKey(v: string | undefined | null): v is SourceKey {
  return v === '>' || v === 'b' || v === 't' || v === '#' || v === 'h'
}

function searchTagQuery(name: string): string {
  return /\s/.test(name) ? `tag:"${name}"` : `tag:${name}`
}

function jumpToTOC(noteId: string, line: number, kind: 'heading' | 'task', text: string): void {
  const s = useStore.getState()
  const note = s.notes.find((n) => n.id === noteId)
  if (!note) return
  const active = getActiveEditorView()
  const editorHost = document.querySelector('.note-editor')
  const editorOnNote = editorHost?.getAttribute('data-note-id') === noteId
  if (active && editorOnNote) {
    revealLine(line)
    return
  }
  // Preview-only: scroll the rendered document to the matching heading / task.
  const root = document.querySelector<HTMLElement>('.preview-pane-col .markdown-body')
  if (!root) {
    if (active) revealLine(line)
    return
  }
  if (kind === 'heading') {
    const toc = extractTOC(note.body)
    const headingIdx = toc.findIndex((i) => i.kind === 'heading' && i.line === line)
    if (headingIdx < 0) return
    const before = toc.slice(0, headingIdx + 1).filter((i) => i.kind === 'heading')
    const seen = new Map<string, number>()
    let slug = ''
    for (const h of before) {
      const base = slugifyHeading(h.text)
      const n = seen.get(base) ?? 0
      seen.set(base, n + 1)
      slug = n === 0 ? base : `${base}-${n}`
    }
    const el = root.querySelector<HTMLElement>(`[id="${CSS.escape(slug)}"]`)
    el?.scrollIntoView({ block: 'start', behavior: 'smooth' })
    return
  }
  const tasks = extractTOC(note.body).filter((i) => i.kind === 'task')
  const taskIdx = tasks.findIndex((t) => t.line === line)
  const els = Array.from(root.querySelectorAll<HTMLElement>('li.task-list-item'))
  if (taskIdx >= 0) els[taskIdx]?.scrollIntoView({ block: 'center', behavior: 'smooth' })
  else if (text) {
    const match = els.find((el) => (el.textContent ?? '').trim().startsWith(text))
    match?.scrollIntoView({ block: 'center', behavior: 'smooth' })
  }
}

function commandItem(cmd: AppCommand, indices: number[] | undefined, mixed: boolean): PaletteItem {
  const shortcut = shortcutLabel(cmd.id)
  return {
    key: `cmd:${cmd.id}`,
    kind: 'command',
    title: cmd.title,
    subtitle: cmd.category,
    indices,
    icon: <CommandGlyph size={15} />,
    right: shortcut ? <kbd className="kbd">{shortcut}</kbd> : mixed ? <span className="palette-kind">Command</span> : undefined,
    run: () => runCommand(cmd.id)
  }
}

function matchCommand(cmd: AppCommand, q: string): { score: number; indices?: number[] } | null {
  const byTitle = fuzzyMatch(q, cmd.title)
  if (byTitle) return { score: byTitle.score, indices: byTitle.indices }
  const alt = fuzzyMatch(q, `${cmd.category} ${cmd.keywords ?? ''}`)
  if (alt) return { score: alt.score - 14 }
  return null
}

function buildCommandSection(q: string, mixed: boolean): Section {
  const enabled = COMMANDS.filter((c) => (c.enabled ? c.enabled() : true))
  let rows: { cmd: AppCommand; score: number; indices?: number[] }[]
  if (!q) {
    rows = enabled.map((cmd) => ({ cmd, score: 0 }))
  } else {
    const matched: Array<{ cmd: AppCommand; score: number; indices?: number[] }> = []
    for (const cmd of enabled) {
      const m = matchCommand(cmd, q)
      if (m) matched.push({ cmd, score: m.score, indices: m.indices })
    }
    matched.sort((a, b) => b.score - a.score)
    rows = matched.slice(0, mixed ? 7 : 60)
  }
  const items = rows.map((r) => commandItem(r.cmd, r.indices, mixed))
  return { label: 'Commands', items, best: rows[0]?.score ?? 0, order: 0 }
}

function buildNotebookSection(q: string, state: AppState, mixed: boolean): Section {
  const flat = flattenNotebooks(state.notebooks)
  const rows = flat
    .map((f) => {
      const nb = f.notebook
      const path = f.path.map((p) => p.name).join(' / ')
      let score: number | null = null
      let indices: number[] | undefined
      if (!q) score = 0
      else {
        const byName = fuzzyMatch(q, nb.name)
        if (byName) {
          score = byName.score + 8
          indices = byName.indices
        } else {
          const byPath = fuzzyMatch(q, path)
          if (byPath) score = byPath.score
        }
      }
      return score === null ? null : { f, nb, score, indices }
    })
    .filter((r): r is NonNullable<typeof r> => r !== null)
    .sort((a, b) => b.score - a.score)
  const limited = q && mixed ? rows.slice(0, 6) : rows
  const items: PaletteItem[] = limited.map(({ f, nb, indices }) => {
    const parentPath = f.path
      .slice(0, -1)
      .map((p) => p.name)
      .join(' / ')
    const count = countNotesInTree(state.notes, state.notebooks, nb.id)
    const parts: string[] = []
    if (parentPath) parts.push(parentPath)
    parts.push(`${count} ${count === 1 ? 'note' : 'notes'}`)
    if (state.workspaceId === nb.id) parts.unshift('Workspace')
    return {
      key: `nb:${nb.id}`,
      kind: 'notebook',
      title: nb.name,
      subtitle: parts.join(' · '),
      indices,
      icon: <NotebookIcon name={nb.icon} size={15} />,
      right: mixed ? <span className="palette-kind">Notebook</span> : undefined,
      run: (mods) => {
        const cur = useStore.getState()
        if (mods.mod) {
          cur.openWorkspace(nb.id)
          return
        }
        if (mods.shift) {
          if (!cur.selectedNoteId) {
            cur.pushToast('Open a note first to move it into this notebook', { kind: 'error' })
            return
          }
          const target = cur.notes.find((n) => n.id === cur.selectedNoteId)
          if (!target || target.deletedAt || target.isTemplate) {
            cur.pushToast('Open a live note first to move it into this notebook', { kind: 'error' })
            return
          }
          if (target.bookId === nb.id) {
            cur.pushToast(`Already in ${nb.name}`, { duration: 1800 })
            return
          }
          cur.moveNotesToBook([target.id], nb.id)
          return
        }
        cur.setView({ type: 'notebook', id: nb.id })
      }
    }
  })
  return { label: 'Notebooks', items, best: rows[0]?.score ?? 0, order: 1 }
}

function buildTagSection(q: string, state: AppState, mixed: boolean): Section {
  const counts = new Map<string, number>()
  for (const n of state.notes) {
    if (n.deletedAt || n.isTemplate) continue
    for (const id of n.tags) counts.set(id, (counts.get(id) ?? 0) + 1)
  }
  const rows = state.tags
    .map((tag) => {
      const m = q ? fuzzyMatch(q, tag.name) : { score: 0, indices: [] as number[] }
      return m ? { tag, score: m.score, indices: m.indices } : null
    })
    .filter((r): r is NonNullable<typeof r> => r !== null)
    .sort((a, b) => b.score - a.score)
  const limited = q && mixed ? rows.slice(0, 5) : rows
  const items: PaletteItem[] = limited.map(({ tag, indices }) => {
    const count = counts.get(tag.id) ?? 0
    return {
      key: `tag:${tag.id}`,
      kind: 'tag',
      title: tag.name,
      subtitle: `${count} ${count === 1 ? 'note' : 'notes'}`,
      indices,
      icon: <span className="tag-dot" style={{ background: tag.color }} />,
      right: mixed ? <span className="palette-kind">Tag</span> : undefined,
      run: (mods) => {
        const cur = useStore.getState()
        if (mods.mod) {
          cur.setView({ type: 'all' })
          useStore.getState().setSearch(searchTagQuery(tag.name))
          useStore.getState().requestFocus('search')
          return
        }
        if (mods.shift) {
          const target = cur.selectedNoteId ? cur.notes.find((n) => n.id === cur.selectedNoteId) : null
          if (!target || target.deletedAt || target.isTemplate) {
            cur.pushToast('Open a live note first to tag it', { kind: 'error' })
            return
          }
          if (target.tags.includes(tag.id)) {
            cur.pushToast(`Already tagged #${tag.name}`, { duration: 1800 })
            return
          }
          cur.addTagToNote(target.id, tag.id)
          cur.pushToast(`Tagged with #${tag.name}`, { kind: 'success', duration: 1800 })
          return
        }
        cur.setView({ type: 'tag', id: tag.id })
      }
    }
  })
  return { label: 'Tags', items, best: rows[0]?.score ?? 0, order: 2 }
}

function tocNoteOf(state: AppState): Note | null {
  if (state.view.type === 'templates') return null
  if (!state.selectedNoteId) return null
  const note = state.notes.find((n) => n.id === state.selectedNoteId && !n.isTemplate)
  return note ?? null
}

function buildTocSection(q: string, state: AppState, mixed: boolean): Section {
  const note = tocNoteOf(state)
  if (!note) return { label: 'Headings in this note', items: [], best: 0, order: 3 }
  const entries = extractTOC(note.body)
  const rows = entries
    .map((entry) => {
      if (!q) return { entry, score: 0, indices: [] as number[] }
      const m = fuzzyMatch(q, entry.text)
      return m ? { entry, score: m.score, indices: m.indices } : null
    })
    .filter((r): r is NonNullable<typeof r> => r !== null)
  const limited = q && mixed ? [...rows].sort((a, b) => b.score - a.score).slice(0, 5) : rows
  const items: PaletteItem[] = limited.map(({ entry, indices }) => ({
    key: `toc:${entry.line}:${entry.kind}`,
    kind: 'toc',
    title: entry.text || '(untitled)',
    subtitle: entry.kind === 'task' ? `Task · line ${entry.line}${entry.checked ? ' · done' : ''}` : `Line ${entry.line}`,
    indices,
    indent: entry.kind === 'heading' ? Math.min(5, entry.level - 1) * 14 : 0,
    icon:
      entry.kind === 'task' ? (
        <CheckSquare size={14} style={{ color: entry.checked ? 'var(--success)' : undefined }} />
      ) : (
        <Hash size={14} />
      ),
    right: mixed ? <span className="palette-kind">Heading</span> : <span className="palette-kind">L{entry.line}</span>,
    run: () => jumpToTOC(note.id, entry.line, entry.kind, entry.text)
  }))
  return { label: 'Headings in this note', items, best: rows.reduce((m, r) => Math.max(m, r.score), 0), order: 3 }
}

function buildThemeSection(q: string, state: AppState, mixed: boolean): Section {
  const rows = THEMES.map((theme) => {
    if (!q) return { theme, score: 0, indices: [] as number[] }
    const byName = fuzzyMatch(q, theme.name)
    if (byName) return { theme, score: byName.score, indices: byName.indices }
    const alt = fuzzyMatch(q, `${theme.appearance} theme`)
    if (alt) return { theme, score: alt.score - 14, indices: [] as number[] }
    return null
  })
    .filter((r): r is NonNullable<typeof r> => r !== null)
    .sort((a, b) => b.score - a.score)
  const limited = q && mixed ? rows.slice(0, 4) : rows
  const current = state.settings.themeId
  const items: PaletteItem[] = limited.map(({ theme, indices }) => ({
    key: `theme:${theme.id}`,
    kind: 'theme',
    title: theme.name,
    subtitle: `${theme.appearance === 'dark' ? 'Dark' : 'Light'} theme${theme.id === current ? ' · current' : ''}`,
    indices,
    icon: <ThemeSwatch theme={theme} className="theme-swatch-sm" />,
    right: mixed ? (
      <span className="palette-kind">Theme</span>
    ) : theme.id === current ? (
      <span className="palette-kind">current</span>
    ) : undefined,
    run: () => {
      const cur = useStore.getState()
      cur.setTheme(theme.id)
      cur.pushToast(`Theme: ${theme.name}`, { duration: 1800 })
    }
  }))
  return { label: 'Themes', items, best: rows[0]?.score ?? 0, order: 4 }
}

function sourceCount(key: SourceKey, state: AppState): number {
  switch (key) {
    case '>':
      return COMMANDS.filter((c) => (c.enabled ? c.enabled() : true)).length
    case 'b':
      return state.notebooks.length
    case 't':
      return state.tags.length
    case '#':
      return tocNoteOf(state) ? extractTOC(tocNoteOf(state)!.body).length : 0
    case 'h':
      return THEMES.length
  }
}

interface BuildResult {
  sections: Section[]
  items: PaletteItem[]
}

function buildItems(
  prefix: SourceKey | null,
  query: string,
  state: AppState,
  openSource: (key: SourceKey) => void
): BuildResult {
  const q = query.trim()

  if (!prefix && !q) {
    const items: PaletteItem[] = SOURCE_KEYS.map((key) => {
      const meta = SOURCE_META[key]
      return {
        key: `src:${key}`,
        kind: 'source',
        title: meta.label,
        subtitle: meta.description,
        icon: <span className="palette-key-badge">{key}</span>,
        right: <span className="palette-kind">{sourceCount(key, state)}</span>,
        run: () => openSource(key)
      }
    })
    return { sections: [{ label: 'Sources', items, best: 0, order: 0 }], items }
  }

  const builders: Record<SourceKey, () => Section> = {
    '>': () => buildCommandSection(q, prefix === null),
    b: () => buildNotebookSection(q, state, prefix === null),
    t: () => buildTagSection(q, state, prefix === null),
    '#': () => buildTocSection(q, state, prefix === null),
    h: () => buildThemeSection(q, state, prefix === null)
  }

  if (prefix) {
    const section = builders[prefix]()
    return { sections: [{ ...section, label: '' }], items: section.items }
  }

  // Plain query: search every source and present grouped results, best source first.
  const sections = SOURCE_KEYS.map((key) => builders[key]())
    .filter((s) => s.items.length > 0)
    .sort((a, b) => b.best - a.best || a.order - b.order)
  const items = sections.flatMap((s) => s.items)
  return { sections, items }
}

interface Hint {
  keys: string
  label: string
  state?: 'on' | 'dim'
}

function footerHints(kind: ItemKind | null, isMac: boolean, heldMod: boolean, heldShift: boolean): Hint[] {
  const enter = formatKeyCombo('Enter', isMac)
  const modEnter = formatKeyCombo('Mod+Enter', isMac)
  const shiftEnter = formatKeyCombo('Shift+Enter', isMac)
  const hints: Hint[] = []

  const triple = (plain: string, modLabel: string, shiftLabel: string): Hint[] => {
    if (heldMod) {
      return [
        { keys: modEnter, label: modLabel, state: 'on' },
        { keys: enter, label: plain, state: 'dim' }
      ]
    }
    if (heldShift) {
      return [
        { keys: shiftEnter, label: shiftLabel, state: 'on' },
        { keys: enter, label: plain, state: 'dim' }
      ]
    }
    return [
      { keys: enter, label: plain },
      { keys: modEnter, label: modLabel, state: 'dim' },
      { keys: shiftEnter, label: shiftLabel, state: 'dim' }
    ]
  }

  switch (kind) {
    case 'notebook':
      hints.push(...triple('Open notebook', 'Open as workspace', 'Move current note here'))
      break
    case 'tag':
      hints.push(...triple('Show tagged notes', 'Search with tag:', 'Tag current note'))
      break
    case 'toc':
      hints.push({ keys: enter, label: 'Jump to line' })
      break
    case 'theme':
      hints.push({ keys: enter, label: 'Apply theme' })
      break
    case 'command':
      hints.push({ keys: enter, label: 'Run command' })
      break
    case 'source':
      hints.push({ keys: enter, label: 'Browse source' })
      break
    default:
      break
  }
  return hints
}

export function CommandPalette(): ReactNode {
  const palette = useStore((s) => s.palette)
  if (!palette.open) return null
  return <PaletteInner key={palette.seq} initialPrefix={palette.initialPrefix} initialQuery={palette.initialQuery} />
}

function PaletteInner({ initialPrefix, initialQuery }: { initialPrefix?: string; initialQuery?: string }): ReactNode {
  const state = useStore()
  const isMac = isMacPlatform()
  const startedWithPrefix = useRef(isSourceKey(initialPrefix)).current
  const [prefix, setPrefix] = useState<SourceKey | null>(isSourceKey(initialPrefix) ? initialPrefix : null)
  const [query, setQuery] = useState(initialQuery ?? '')
  const [active, setActive] = useState(0)
  const [heldMod, setHeldMod] = useState(false)
  const [heldShift, setHeldShift] = useState(false)
  const inputRef = useRef<HTMLInputElement>(null)
  const listRef = useRef<HTMLDivElement>(null)

  const openSource = (key: SourceKey): void => {
    setPrefix(key)
    setQuery('')
    setActive(0)
    requestAnimationFrame(() => inputRef.current?.focus())
  }

  const { sections, items } = useMemo(
    () => buildItems(prefix, query, state, openSource),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [prefix, query, state.notes, state.tags, state.notebooks, state.selectedNoteId, state.view, state.workspaceId, state.settings.themeId, state.settings.lastNoteId]
  )

  const activeItem = items[Math.min(active, items.length - 1)] ?? null

  useEffect(() => {
    inputRef.current?.focus()
  }, [prefix])

  useEffect(() => {
    setActive((i) => Math.min(i, Math.max(0, items.length - 1)))
  }, [items.length])

  useEffect(() => {
    const el = listRef.current?.querySelector('.palette-item.is-active')
    el?.scrollIntoView({ block: 'nearest' })
  }, [active, items])

  useEffect(() => {
    const down = (e: KeyboardEvent): void => {
      setHeldMod(isMac ? e.metaKey : e.ctrlKey)
      setHeldShift(e.shiftKey)
    }
    const up = (e: KeyboardEvent): void => {
      setHeldMod(isMac ? e.metaKey : e.ctrlKey)
      setHeldShift(e.shiftKey)
    }
    const blur = (): void => {
      setHeldMod(false)
      setHeldShift(false)
    }
    window.addEventListener('keydown', down, true)
    window.addEventListener('keyup', up, true)
    window.addEventListener('blur', blur)
    return () => {
      window.removeEventListener('keydown', down, true)
      window.removeEventListener('keyup', up, true)
      window.removeEventListener('blur', blur)
    }
  }, [isMac])

  const execute = (item: PaletteItem | null, mods: { mod: boolean; shift: boolean }): void => {
    if (!item) return
    if (item.kind === 'source') {
      item.run(mods)
      return
    }
    const seqBefore = useStore.getState().palette.seq
    item.run(mods)
    const after = useStore.getState().palette
    // Close this palette unless the command itself closed it or opened a fresh palette (a scoped source).
    if (after.open && after.seq === seqBefore) useStore.getState().closePalette()
  }

  const handleChange = (raw: string): void => {
    if (!prefix) {
      const m = raw.match(/^([>bt#h])\s(.*)$/s)
      if (m && isSourceKey(m[1])) {
        setPrefix(m[1])
        setQuery(m[2].replace(/^\s+/, ''))
        setActive(0)
        return
      }
    }
    setQuery(raw)
    setActive(0)
  }

  const leaveScope = (): void => {
    setPrefix(null)
    setQuery('')
    setActive(0)
    inputRef.current?.focus()
  }

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>): void => {
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      if (items.length > 0) setActive((i) => (i + 1) % items.length)
      return
    }
    if (e.key === 'ArrowUp') {
      e.preventDefault()
      if (items.length > 0) setActive((i) => (i - 1 + items.length) % items.length)
      return
    }
    if (e.key === 'Enter') {
      e.preventDefault()
      const item = items[active]
      if (!item) return
      execute(item, { mod: isMac ? e.metaKey : e.ctrlKey, shift: e.shiftKey })
      return
    }
    if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      if (query) {
        setQuery('')
        setActive(0)
        return
      }
      if (prefix && !startedWithPrefix) {
        setPrefix(null)
        setActive(0)
        return
      }
      useStore.getState().closePalette()
      return
    }
    if (e.key === 'Backspace' && query === '' && prefix) {
      e.preventDefault()
      leaveScope()
    }
  }

  const placeholder = prefix
    ? SOURCE_META[prefix].placeholder
    : 'Search commands, notebooks, tags, headings, themes…'

  const hints = footerHints(activeItem?.kind ?? null, isMac, heldMod, heldShift)
  const isPlainEmpty = !prefix && query.trim() === ''

  const emptyMessage = (() => {
    if (items.length > 0) return null
    if (prefix === '#') return 'Open a note to jump to its headings.'
    if (prefix) return query.trim() ? `No ${SOURCE_META[prefix].label.toLowerCase()} match “${query.trim()}”.` : `No ${SOURCE_META[prefix].label.toLowerCase()} available yet.`
    return `No results for “${query.trim()}” across your workspace.`
  })()

  let flatIndex = -1

  return (
    <div
      className="palette-overlay"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) useStore.getState().closePalette()
      }}
    >
      <div className="palette" role="dialog" aria-modal="true" aria-label="Telescope">
        <div className="palette-input-row">
          {prefix ? (
            <button
              type="button"
              className="palette-prefix"
              title="Back to all sources (backspace)"
              onClick={leaveScope}
            >
              {prefix}
            </button>
          ) : (
            <Search size={17} className="palette-search-icon" />
          )}
          <input
            ref={inputRef}
            className="palette-input"
            type="text"
            value={query}
            placeholder={placeholder}
            aria-label="Telescope query"
            spellCheck={false}
            autoComplete="off"
            autoFocus
            onChange={(e) => handleChange(e.target.value)}
            onKeyDown={onKeyDown}
          />
          {prefix && <span className="palette-scope-label">{SOURCE_META[prefix].label}</span>}
        </div>

        <div className="palette-list" ref={listRef} role="listbox" aria-label="Results">
          {isPlainEmpty && (
            <div className="palette-tip">
              Type to search everything, or start with <code>&gt;</code> <code>b</code> <code>t</code> <code>#</code>{' '}
              <code>h</code> followed by a space to scope.
            </div>
          )}
          {sections.map((section, si) => (
            <div key={`${section.label}:${si}`} className="palette-section-group">
              {section.label && <div className="palette-section">{section.label}</div>}
              {section.items.map((item) => {
                flatIndex += 1
                const idx = flatIndex
                return (
                  <div
                    key={item.key}
                    role="option"
                    aria-selected={idx === active}
                    className={cx('palette-item', idx === active && 'is-active', item.kind === 'source' && 'is-source')}
                    onMouseMove={() => {
                      if (active !== idx) setActive(idx)
                    }}
                    onMouseDown={(e) => e.preventDefault()}
                    onClick={(e) => execute(item, { mod: isMac ? e.metaKey : e.ctrlKey, shift: e.shiftKey })}
                  >
                    <span className="palette-item-icon" style={item.indent ? { marginLeft: item.indent } : undefined}>
                      {item.icon}
                    </span>
                    <span className="palette-item-main">
                      <span className="palette-item-title">
                        <HighlightMatches text={item.title} indices={item.indices} />
                      </span>
                      {item.subtitle && <span className="palette-item-sub">{item.subtitle}</span>}
                    </span>
                    {item.right && <span className="palette-item-right">{item.right}</span>}
                  </div>
                )
              })}
            </div>
          ))}
          {emptyMessage && (
            <div className="palette-empty">
              <Search size={22} strokeWidth={1.5} />
              <div>{emptyMessage}</div>
              {prefix && (
                <button type="button" className="btn sm" onClick={leaveScope}>
                  Back to all sources
                </button>
              )}
            </div>
          )}
        </div>

        <div className="palette-footer">
          {hints.map((h, i) => (
            <span key={i} className={cx('palette-hint', h.state === 'on' && 'is-active', h.state === 'dim' && 'is-dim')}>
              <kbd className="kbd">{h.keys}</kbd>
              <span>{h.label}</span>
            </span>
          ))}
          {items.length > 1 && (
            <span className="palette-hint">
              <kbd className="kbd">↑↓</kbd>
              <span>navigate</span>
            </span>
          )}
          {prefix && (
            <span className="palette-hint">
              <kbd className="kbd">⌫</kbd>
              <span>back</span>
            </span>
          )}
          <span className="palette-hint">
            <kbd className="kbd">{formatKeyCombo('Escape', isMac)}</kbd>
            <span>{query ? 'clear' : 'close'}</span>
          </span>
          {prefix && !startedWithPrefix && !query && (
            <span className="palette-hint is-dim">
              <span>esc again to close</span>
            </span>
          )}
        </div>
      </div>
    </div>
  )
}
