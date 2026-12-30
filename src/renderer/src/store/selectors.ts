import type { AppState } from './useStore'
import type { Note, Tag, TemplateEntry, View } from '../types'
import { notebookTreeIds } from '../lib/notebooks'
import { highlightTerms, matchesQuery, parseQuery, scoreNote } from '../lib/search'
import { listAllTemplates } from '../lib/templates'

export type ViewState = Pick<AppState, 'notebooks' | 'workspaceId' | 'view'>

/** Notebook ids in the active workspace, or null when not in workspace mode. */
export function workspaceIds(state: Pick<AppState, 'notebooks' | 'workspaceId'>): Set<string> | null {
  if (!state.workspaceId) return null
  if (!state.notebooks.some((b) => b.id === state.workspaceId)) return null
  return notebookTreeIds(state.notebooks, state.workspaceId)
}

/** True when the note belongs to the current sidebar view, ignoring the search query. */
export function noteInViewBase(note: Note, view: View, state: ViewState): boolean {
  if (view.type === 'templates') return false
  if (view.type === 'trash') return note.deletedAt !== null && !note.isTemplate
  if (note.deletedAt || note.isTemplate) return false
  const ws = workspaceIds(state)
  if (ws && !ws.has(note.bookId)) return false
  switch (view.type) {
    case 'all':
      return true
    case 'pinned':
      return note.pinned
    case 'notebook':
      return notebookTreeIds(state.notebooks, view.id).has(note.bookId)
    case 'status':
      return note.status === view.status
    case 'tag':
      return note.tags.includes(view.id)
    default:
      return false
  }
}

export interface VisibleNotesOptions {
  /** Ignore the pin-first ordering (used by tests or custom listings). */
  noPinFirst?: boolean
}

/**
 * The note list for the current view, scope and search query.
 * - Search respects the current view locally, or all live notes when "search all notes" is on.
 * - Pinned notes stay on top; matching notes are ranked by relevance, then sort order.
 */
export function visibleNotes(state: AppState, options: VisibleNotesOptions = {}): Note[] {
  const { view, notes, settings, search, searchGlobal } = state
  if (view.type === 'templates') return []
  const parsed = parseQuery(search)
  const hasQuery = !parsed.empty
  const ctx = { notebooks: state.notebooks, tags: state.tags }

  let pool: Note[]
  if (view.type === 'trash') {
    pool = notes.filter((n) => n.deletedAt !== null && !n.isTemplate)
  } else if (searchGlobal && hasQuery) {
    // Global search widens the search beyond the current sidebar view.
    pool = notes.filter((n) => !n.deletedAt && !n.isTemplate)
  } else {
    pool = notes.filter((n) => noteInViewBase(n, view, state))
  }

  if (hasQuery) pool = pool.filter((n) => matchesQuery(n, parsed, ctx))

  const scored = hasQuery ? new Map(pool.map((n) => [n.id, scoreNote(n, parsed)])) : null

  pool.sort((a, b) => {
    if (!options.noPinFirst && a.pinned !== b.pinned) return a.pinned ? -1 : 1
    if (scored) {
      const diff = (scored.get(b.id) ?? 0) - (scored.get(a.id) ?? 0)
      if (diff !== 0) return diff
    }
    if (settings.sortOrder === 'title') {
      const diff = (a.title.trim() || 'Untitled').localeCompare(b.title.trim() || 'Untitled')
      if (diff !== 0) return diff
    } else if (settings.sortOrder === 'created') {
      if (a.createdAt !== b.createdAt) return b.createdAt - a.createdAt
    } else if (a.updatedAt !== b.updatedAt) {
      return b.updatedAt - a.updatedAt
    }
    return b.createdAt - a.createdAt
  })

  return pool
}

/** Terms to highlight in the note list for the active search. */
export function currentHighlightTerms(state: Pick<AppState, 'search'>): string[] {
  const parsed = parseQuery(state.search)
  if (parsed.empty) return []
  return highlightTerms(parsed)
}

export function currentQuery(state: Pick<AppState, 'search'>): ReturnType<typeof parseQuery> {
  return parseQuery(state.search)
}

/** All templates (custom + built-in) filtered by the search box when browsing the Templates view. */
export function visibleTemplates(state: AppState): TemplateEntry[] {
  const all = listAllTemplates(state.notes)
  const q = state.search.trim().toLowerCase()
  if (!q) return all
  return all.filter((t) => `${t.name} ${t.description} ${t.category}`.toLowerCase().includes(q))
}

export function selectedTemplate(state: AppState): TemplateEntry | null {
  if (state.view.type !== 'templates') return null
  const entries = listAllTemplates(state.notes)
  return entries.find((e) => e.key === state.selectedTemplateKey) ?? entries[0] ?? null
}

export function tagById(tags: Tag[], id: string): Tag | undefined {
  return tags.find((t) => t.id === id)
}
