import { create } from 'zustand'
import type {
  DialogState,
  EditorMode,
  FocusRequest,
  MenuItemDef,
  Note,
  Notebook,
  NoteStatus,
  PersistedData,
  Settings,
  SettingsTab,
  Tag,
  Toast,
  View
} from '../types'
import { BUILTIN_TEMPLATES } from '../data/templates'
import { DEFAULT_THEME_ID, TAG_COLORS, THEMES, getTheme } from '../data/themes'
import { createSeedData, defaultSettings, INBOX_ID } from '../data/seed'
import { uid } from '../lib/id'
import { clamp } from '../lib/text'
import { notebookTreeIds, safeBookId } from '../lib/notebooks'
import { matchesQuery, parseQuery } from '../lib/search'
import { findTemplate, listAllTemplates, processTemplateText } from '../lib/templates'
import { visibleNotes } from './selectors'

const VALID_STATUSES: NoteStatus[] = ['none', 'active', 'onHold', 'completed', 'dropped']
const VALID_MODES: EditorMode[] = ['edit', 'split', 'preview']

let seqCounter = 0
function nextSeq(): number {
  seqCounter += 1
  return seqCounter
}

function validStatus(v: unknown): v is NoteStatus {
  return typeof v === 'string' && (VALID_STATUSES as string[]).includes(v)
}

/** Validates, repairs and fills defaults for data loaded from disk or a backup file. */
export function normalisePersisted(input: unknown): PersistedData | null {
  if (!input || typeof input !== 'object') return null
  const wrapper = input as Record<string, unknown>
  const candidate = (wrapper.data && typeof wrapper.data === 'object' ? wrapper.data : wrapper) as Partial<PersistedData>
  if (!Array.isArray(candidate.notes) || !Array.isArray(candidate.notebooks)) return null

  const notebooks: Notebook[] = []
  for (const raw of candidate.notebooks) {
    if (!raw || typeof raw !== 'object') continue
    const nb = raw as Partial<Notebook>
    if (typeof nb.id !== 'string' || typeof nb.name !== 'string') continue
    notebooks.push({
      id: nb.id,
      name: nb.name || 'Notebook',
      parentId: typeof nb.parentId === 'string' ? nb.parentId : null,
      icon: typeof nb.icon === 'string' ? nb.icon : 'notebook',
      createdAt: typeof nb.createdAt === 'number' ? nb.createdAt : Date.now()
    })
  }
  if (!notebooks.some((b) => b.parentId === null)) {
    notebooks.unshift({ id: INBOX_ID, name: 'Inbox', parentId: null, icon: 'inbox', createdAt: Date.now() })
  }
  const ids = new Set(notebooks.map((b) => b.id))
  for (const nb of notebooks) {
    if (nb.parentId && (!ids.has(nb.parentId) || nb.parentId === nb.id)) nb.parentId = null
  }
  // Break any cycles by walking parents.
  for (const nb of notebooks) {
    const seen = new Set<string>([nb.id])
    let cur: Notebook | undefined = nb
    while (cur && cur.parentId) {
      if (seen.has(cur.parentId)) {
        cur.parentId = null
        break
      }
      seen.add(cur.parentId)
      cur = notebooks.find((b) => b.id === cur!.parentId)
    }
  }
  const inbox = notebooks.find((b) => b.parentId === null)!.id

  const tags: Tag[] = []
  for (const raw of Array.isArray(candidate.tags) ? candidate.tags : []) {
    if (!raw || typeof raw !== 'object') continue
    const t = raw as Partial<Tag>
    if (typeof t.id !== 'string' || typeof t.name !== 'string' || !t.name.trim()) continue
    tags.push({
      id: t.id,
      name: t.name.trim(),
      color: typeof t.color === 'string' && /^#[0-9a-fA-F]{3,8}$/.test(t.color) ? t.color : TAG_COLORS[tags.length % TAG_COLORS.length].value
    })
  }
  const tagIds = new Set(tags.map((t) => t.id))

  const notes: Note[] = []
  for (const raw of candidate.notes) {
    if (!raw || typeof raw !== 'object') continue
    const n = raw as Partial<Note>
    if (typeof n.id !== 'string') continue
    const now = Date.now()
    notes.push({
      id: n.id,
      title: typeof n.title === 'string' ? n.title : '',
      body: typeof n.body === 'string' ? n.body : '',
      bookId: typeof n.bookId === 'string' && ids.has(n.bookId) ? n.bookId : inbox,
      tags: Array.isArray(n.tags) ? Array.from(new Set(n.tags.filter((id): id is string => typeof id === 'string' && tagIds.has(id)))) : [],
      status: validStatus(n.status) ? n.status : 'none',
      pinned: Boolean(n.pinned),
      createdAt: typeof n.createdAt === 'number' ? n.createdAt : now,
      updatedAt: typeof n.updatedAt === 'number' ? n.updatedAt : now,
      deletedAt: typeof n.deletedAt === 'number' ? n.deletedAt : null,
      trashedFromBookId: typeof n.trashedFromBookId === 'string' ? n.trashedFromBookId : undefined,
      isTemplate: n.isTemplate === true ? true : undefined
    })
  }

  const defaults = defaultSettings()
  const s = (candidate.settings && typeof candidate.settings === 'object' ? candidate.settings : {}) as Partial<Settings>
  const settings: Settings = {
    ...defaults,
    ...s,
    themeId: THEMES.some((t) => t.id === s.themeId) ? (s.themeId as string) : DEFAULT_THEME_ID,
    lastThemeByAppearance: {
      dark: s.lastThemeByAppearance?.dark && THEMES.some((t) => t.id === s.lastThemeByAppearance!.dark) ? s.lastThemeByAppearance.dark : defaults.lastThemeByAppearance.dark,
      light: s.lastThemeByAppearance?.light && THEMES.some((t) => t.id === s.lastThemeByAppearance!.light) ? s.lastThemeByAppearance.light : defaults.lastThemeByAppearance.light
    },
    editorMode: VALID_MODES.includes(s.editorMode as EditorMode) ? (s.editorMode as EditorMode) : defaults.editorMode,
    editorFont: s.editorFont === 'sans' || s.editorFont === 'serif' || s.editorFont === 'mono' ? s.editorFont : defaults.editorFont,
    editorFontSize: clamp(Number.isFinite(Number(s.editorFontSize)) ? Number(s.editorFontSize) : defaults.editorFontSize, 11, 22),
    editorLineHeight: clamp(Number.isFinite(Number(s.editorLineHeight)) ? Number(s.editorLineHeight) : defaults.editorLineHeight, 1.3, 2.2),
    showLineNumbers: s.showLineNumbers !== false,
    lineWrapping: s.lineWrapping !== false,
    showToolbar: s.showToolbar !== false,
    spellcheck: s.spellcheck === true,
    defaultStatus: validStatus(s.defaultStatus) ? s.defaultStatus : 'none',
    recentTemplates: Array.isArray(s.recentTemplates) ? s.recentTemplates.filter((x): x is string => typeof x === 'string').slice(0, 6) : [],
    lastBookId: typeof s.lastBookId === 'string' && ids.has(s.lastBookId) ? s.lastBookId : inbox,
    lastNoteId: typeof s.lastNoteId === 'string' ? s.lastNoteId : null,
    collapsedBooks: s.collapsedBooks && typeof s.collapsedBooks === 'object' ? (s.collapsedBooks as Record<string, boolean>) : {},
    sortOrder: s.sortOrder === 'created' || s.sortOrder === 'title' ? s.sortOrder : 'updated',
    sidebarVisible: s.sidebarVisible !== false
  }

  return { notebooks, tags, notes, settings }
}

export interface CreateNoteOptions {
  bookId?: string
  title?: string
  body?: string
  tags?: string[]
  status?: NoteStatus
  asTemplate?: boolean
}

export interface AppState {
  // ---- persisted data ----
  loaded: boolean
  notebooks: Notebook[]
  tags: Tag[]
  notes: Note[]
  settings: Settings
  saveState: 'idle' | 'saving' | 'saved' | 'error'
  lastSavedAt: number | null

  // ---- session / ui ----
  view: View
  selectedNoteId: string | null
  selectedIds: string[]
  selectedTemplateKey: string | null
  search: string
  searchGlobal: boolean
  distractionFree: boolean
  workspaceId: string | null
  historyPast: string[]
  historyFuture: string[]
  focusRequest: FocusRequest | null
  palette: { open: boolean; initialPrefix?: string; initialQuery?: string; seq: number }
  templatePicker: { open: boolean; forNoteId: string | null }
  noteLinkPicker: { open: boolean; from: number; to: number } | null
  settingsOpen: boolean
  settingsTab: SettingsTab
  dialog: DialogState | null
  menu: { x: number; y: number; items: MenuItemDef[] } | null
  toasts: Toast[]

  // ---- lifecycle ----
  hydrate: (raw: unknown) => void
  setSaveState: (saveState: AppState['saveState'], at?: number) => void

  // ---- navigation / ui ----
  setView: (view: View) => void
  openWorkspace: (id: string) => void
  exitWorkspace: () => void
  selectNote: (id: string, opts?: { additive?: boolean; range?: boolean; history?: boolean; force?: boolean }) => void
  goBack: () => void
  goForward: () => void
  requestFocus: (target: FocusRequest['target']) => void
  clearFocusRequest: () => void
  setSearch: (q: string) => void
  setSearchGlobal: (global: boolean) => void
  toggleSearchGlobal: () => void
  setEditorMode: (mode: EditorMode) => void
  toggleEditorPreview: () => void
  toggleSplitPreview: () => void
  toggleSidebar: () => void
  toggleDistractionFree: () => void
  openPalette: (opts?: { prefix?: string; query?: string }) => void
  closePalette: () => void
  openTemplatePicker: (forNoteId?: string | null) => void
  closeTemplatePicker: () => void
  openNoteLinkPicker: (from: number, to: number) => void
  closeNoteLinkPicker: () => void
  openSettings: (tab?: SettingsTab) => void
  closeSettings: () => void
  setSettingsTab: (tab: SettingsTab) => void
  openDialog: (dialog: DialogState) => void
  closeDialog: () => void
  openMenu: (menu: { x: number; y: number; items: MenuItemDef[] }) => void
  closeMenu: () => void
  pushToast: (message: string, opts?: { kind?: Toast['kind']; actionLabel?: string; onAction?: () => void; duration?: number }) => void
  dismissToast: (id: string) => void
  clearSelection: () => void
  selectAllVisible: () => void

  // ---- notes ----
  createNote: (opts?: CreateNoteOptions) => string
  updateNote: (id: string, patch: Partial<Pick<Note, 'title' | 'body' | 'bookId' | 'tags' | 'status' | 'pinned'>>, opts?: { touch?: boolean }) => void
  togglePin: (id: string) => void
  duplicateNote: (id: string) => string | null
  trashNotes: (ids: string[]) => void
  restoreNotes: (ids: string[], bookId?: string) => void
  deleteNotesForever: (ids: string[]) => void
  emptyTrash: () => void
  moveNotesToBook: (ids: string[], bookId: string) => void

  // ---- tags ----
  createTag: (name: string, color?: string) => string | null
  addTagToNote: (noteId: string, nameOrId: string) => void
  removeTagFromNote: (noteId: string, tagId: string) => void
  renameTag: (id: string, name: string) => void
  setTagColor: (id: string, color: string) => void
  deleteTag: (id: string) => void

  // ---- notebooks ----
  createNotebook: (input: { name: string; parentId?: string | null; icon?: string }) => string
  renameNotebook: (id: string, name: string) => void
  setNotebookIcon: (id: string, icon: string) => void
  deleteNotebook: (id: string) => void
  toggleBookCollapsed: (id: string) => void

  // ---- templates ----
  selectTemplate: (key: string) => void
  applyTemplate: (noteId: string, templateKey: string) => boolean
  createNoteFromTemplate: (templateKey: string, bookId?: string) => string | null
  forkBuiltinTemplate: (templateKey: string) => string | null
  deleteTemplate: (noteId: string) => void

  // ---- settings ----
  updateSettings: (patch: Partial<Settings>) => void
  setTheme: (themeId: string) => void
  toggleAppearance: () => void

  // ---- data ----
  importBackup: (data: PersistedData) => void
  resetToDemo: () => void
  importMarkdownFiles: (files: { name: string; content: string }[]) => void
}

export const useStore = create<AppState>()((set, get) => {
  /** After a mutation, make sure the open note still exists in the visible list. */
  const reconcileSelection = (): void => {
    const s = get()
    if (s.view.type === 'templates') return
    const list = visibleNotes(s)
    if (s.selectedNoteId && list.some((n) => n.id === s.selectedNoteId)) {
      const ids = s.selectedIds.filter((id) => list.some((n) => n.id === id))
      if (ids.length !== s.selectedIds.length) {
        set({ selectedIds: ids.length > 0 ? ids : [s.selectedNoteId] })
      }
      return
    }
    const next = list[0]?.id ?? null
    set({
      selectedNoteId: next,
      selectedIds: next ? [next] : [],
      ...(next ? { settings: { ...s.settings, lastNoteId: next } } : {})
    })
  }

  const setViewInternal = (view: View, workspaceIdOverride?: string | null): void => {
    const state = get()
    let workspaceId = workspaceIdOverride !== undefined ? workspaceIdOverride : state.workspaceId
    if (workspaceId) {
      if (view.type !== 'notebook') workspaceId = null
      else if (!notebookTreeIds(state.notebooks, workspaceId).has(view.id)) workspaceId = null
    }
    const searchGlobal = view.type === 'all' ? true : false

    if (view.type === 'templates') {
      const entries = listAllTemplates(state.notes)
      const key = state.selectedTemplateKey && entries.some((e) => e.key === state.selectedTemplateKey) ? state.selectedTemplateKey : (entries[0]?.key ?? null)
      set({
        view,
        workspaceId,
        search: '',
        searchGlobal: true,
        selectedTemplateKey: key,
        selectedIds: [],
        distractionFree: false,
        settingsOpen: false,
        noteLinkPicker: null
      })
      return
    }

    const base = { ...state, view, workspaceId, search: '', searchGlobal }
    const list = visibleNotes(base)
    const keep = list.find((n) => n.id === state.selectedNoteId)?.id
    const first = keep ?? list[0]?.id ?? null
    set({
      view,
      workspaceId,
      search: '',
      searchGlobal,
      selectedNoteId: first,
      selectedIds: first ? [first] : [],
      settings: first ? { ...state.settings, lastNoteId: first } : state.settings,
      distractionFree: false,
      settingsOpen: false,
      noteLinkPicker: null
    })
  }

  return {
    // ---------------- initial state ----------------
    loaded: false,
    notebooks: [],
    tags: [],
    notes: [],
    settings: defaultSettings(),
    saveState: 'idle',
    lastSavedAt: null,

    view: { type: 'all' },
    selectedNoteId: null,
    selectedIds: [],
    selectedTemplateKey: null,
    search: '',
    searchGlobal: true,
    distractionFree: false,
    workspaceId: null,
    historyPast: [],
    historyFuture: [],
    focusRequest: null,
    palette: { open: false, seq: 0 },
    templatePicker: { open: false, forNoteId: null },
    noteLinkPicker: null,
    settingsOpen: false,
    settingsTab: 'general',
    dialog: null,
    menu: null,
    toasts: [],

    // ---------------- lifecycle ----------------
    hydrate: (raw) => {
      const data = normalisePersisted(raw) ?? createSeedData()
      const live = data.notes.filter((n) => !n.deletedAt && !n.isTemplate)
      const last = data.notes.find((n) => n.id === data.settings.lastNoteId && !n.deletedAt && !n.isTemplate) ?? live[0] ?? null
      set({
        loaded: true,
        notebooks: data.notebooks,
        tags: data.tags,
        notes: data.notes,
        settings: { ...data.settings, lastNoteId: last?.id ?? null },
        saveState: 'saved',
        lastSavedAt: Date.now(),
        view: { type: 'all' },
        workspaceId: null,
        selectedNoteId: last?.id ?? null,
        selectedIds: last ? [last.id] : [],
        selectedTemplateKey: null,
        search: '',
        searchGlobal: true,
        distractionFree: false,
        historyPast: [],
        historyFuture: [],
        focusRequest: null,
        palette: { open: false, seq: 0 },
        templatePicker: { open: false, forNoteId: null },
        noteLinkPicker: null,
        settingsOpen: false,
        dialog: null,
        menu: null,
        toasts: []
      })
    },

    setSaveState: (saveState, at) => set((s) => ({ saveState, lastSavedAt: at ?? s.lastSavedAt })),

    // ---------------- navigation / ui ----------------
    setView: (view) => setViewInternal(view),

    openWorkspace: (id) => {
      const state = get()
      if (!state.notebooks.some((b) => b.id === id)) return
      const wsIds = notebookTreeIds(state.notebooks, id)
      const live = state.notes
        .filter((n) => !n.deletedAt && !n.isTemplate && wsIds.has(n.bookId))
        .sort((a, b) => b.updatedAt - a.updatedAt)
      const first = live[0]?.id ?? null
      set({
        workspaceId: id,
        view: { type: 'notebook', id },
        search: '',
        searchGlobal: false,
        selectedNoteId: first,
        selectedIds: first ? [first] : [],
        settings: { ...state.settings, lastNoteId: first ?? state.settings.lastNoteId },
        distractionFree: false,
        settingsOpen: false,
        historyPast: state.selectedNoteId && state.selectedNoteId !== first ? [...state.historyPast.slice(-49), state.selectedNoteId] : state.historyPast,
        historyFuture: []
      })
      get().pushToast(`Workspace: ${state.notebooks.find((b) => b.id === id)?.name ?? 'Notebook'}`)
    },

    exitWorkspace: () => {
      set({ workspaceId: null })
      setViewInternal({ type: 'all' }, null)
    },

    selectNote: (id, opts = {}) => {
      const state = get()
      const note = state.notes.find((n) => n.id === id)
      if (!note) return

      if (opts.additive) {
        const has = state.selectedIds.includes(id)
        let ids = has ? state.selectedIds.filter((x) => x !== id) : [...state.selectedIds, id]
        if (ids.length === 0) ids = [id]
        const focusId = has ? (state.selectedNoteId === id ? ids[ids.length - 1] : state.selectedNoteId) : id
        set({ selectedIds: ids, selectedNoteId: focusId })
        return
      }

      if (opts.range) {
        const list = visibleNotes(state).map((n) => n.id)
        const anchor = state.selectedNoteId ?? id
        const a = list.indexOf(anchor)
        const b = list.indexOf(id)
        if (a !== -1 && b !== -1) {
          const [lo, hi] = a < b ? [a, b] : [b, a]
          set({ selectedIds: list.slice(lo, hi + 1), selectedNoteId: id })
        } else {
          set({ selectedIds: [id], selectedNoteId: id })
        }
        return
      }

      const same = state.selectedNoteId === id && state.selectedIds.length === 1 && state.selectedIds[0] === id
      if (same && !opts.force) return

      const patch: Partial<AppState> = {
        selectedNoteId: id,
        selectedIds: [id],
        distractionFree: false,
        noteLinkPicker: null
      }

      if (opts.history !== false && state.selectedNoteId && state.selectedNoteId !== id) {
        patch.historyPast = [...state.historyPast.slice(-49), state.selectedNoteId]
        patch.historyFuture = []
      }

      if (note.isTemplate) {
        patch.view = { type: 'templates' }
        patch.selectedTemplateKey = `custom:${id}`
        patch.search = ''
      } else if (note.deletedAt) {
        if (state.view.type !== 'trash') {
          patch.view = { type: 'trash' }
          patch.search = ''
          patch.workspaceId = null
        }
        patch.settings = { ...state.settings, lastNoteId: id }
      } else if (state.view.type === 'templates') {
        patch.view = { type: 'notebook', id: note.bookId }
        patch.search = ''
        patch.settings = { ...state.settings, lastNoteId: id }
      } else {
        const ctx = { notebooks: state.notebooks, tags: state.tags }
        const baseOk = !state.workspaceId || notebookTreeIds(state.notebooks, state.workspaceId).has(note.bookId)
        const viewVisible = (() => {
          switch (state.view.type) {
            case 'all':
              return baseOk
            case 'pinned':
              return baseOk && note.pinned
            case 'notebook':
              return notebookTreeIds(state.notebooks, state.view.id).has(note.bookId)
            case 'status':
              return baseOk && note.status === state.view.status
            case 'tag':
              return baseOk && note.tags.includes(state.view.id)
            default:
              return false
          }
        })()
        if (!viewVisible) {
          patch.view = { type: 'notebook', id: note.bookId }
          if (state.workspaceId && !notebookTreeIds(state.notebooks, state.workspaceId).has(note.bookId)) patch.workspaceId = null
        }
        if (state.search.trim() && !matchesQuery(note, parseQuery(state.search), ctx)) {
          patch.search = ''
        }
        patch.settings = { ...state.settings, lastNoteId: id }
      }

      set(patch)
    },

    goBack: () => {
      const state = get()
      const past = [...state.historyPast]
      let target: string | null = null
      while (past.length > 0) {
        const cand = past.pop()!
        const n = state.notes.find((x) => x.id === cand)
        if (n && !n.isTemplate) {
          target = cand
          break
        }
      }
      if (!target) {
        set({ historyPast: [] })
        return
      }
      const future = state.selectedNoteId ? [state.selectedNoteId, ...state.historyFuture].slice(0, 50) : state.historyFuture
      set({ historyPast: past, historyFuture: future })
      get().selectNote(target, { history: false })
    },

    goForward: () => {
      const state = get()
      const future = [...state.historyFuture]
      let target: string | null = null
      while (future.length > 0) {
        const cand = future.shift()!
        const n = state.notes.find((x) => x.id === cand)
        if (n && !n.isTemplate) {
          target = cand
          break
        }
      }
      if (!target) {
        set({ historyFuture: [] })
        return
      }
      const past = state.selectedNoteId ? [...state.historyPast.slice(-49), state.selectedNoteId] : state.historyPast
      set({ historyPast: past, historyFuture: future })
      get().selectNote(target, { history: false })
    },

    requestFocus: (target) => set({ focusRequest: { target, seq: nextSeq() } }),
    clearFocusRequest: () => set({ focusRequest: null }),

    setSearch: (q) => set({ search: q }),
    setSearchGlobal: (global) => set({ searchGlobal: global }),
    toggleSearchGlobal: () => set((s) => ({ searchGlobal: !s.searchGlobal })),

    setEditorMode: (mode) => set((s) => ({ settings: { ...s.settings, editorMode: mode } })),
    toggleEditorPreview: () =>
      set((s) => ({ settings: { ...s.settings, editorMode: s.settings.editorMode === 'edit' ? 'preview' : 'edit' } })),
    toggleSplitPreview: () =>
      set((s) => ({ settings: { ...s.settings, editorMode: s.settings.editorMode === 'split' ? 'edit' : 'split' } })),
    toggleSidebar: () => set((s) => ({ settings: { ...s.settings, sidebarVisible: !s.settings.sidebarVisible } })),
    toggleDistractionFree: () => set((s) => ({ distractionFree: !s.distractionFree })),

    openPalette: (opts) =>
      set((s) => ({
        palette: { open: true, initialPrefix: opts?.prefix, initialQuery: opts?.query, seq: nextSeq() },
        menu: null,
        dialog: null,
        templatePicker: { open: false, forNoteId: null },
        settingsOpen: false,
        distractionFree: false
      })),
    closePalette: () => set((s) => ({ palette: { open: false, seq: s.palette.seq } })),

    openTemplatePicker: (forNoteId) =>
      set({ templatePicker: { open: true, forNoteId: forNoteId ?? get().selectedNoteId }, menu: null, dialog: null }),
    closeTemplatePicker: () => set({ templatePicker: { open: false, forNoteId: null } }),

    openNoteLinkPicker: (from, to) => set({ noteLinkPicker: { open: true, from, to } }),
    closeNoteLinkPicker: () => set({ noteLinkPicker: null }),

    openSettings: (tab) =>
      set((s) => ({
        settingsOpen: true,
        settingsTab: tab ?? s.settingsTab,
        palette: { open: false, seq: s.palette.seq },
        menu: null,
        dialog: null,
        templatePicker: { open: false, forNoteId: null },
        distractionFree: false
      })),
    closeSettings: () => set({ settingsOpen: false }),
    setSettingsTab: (tab) => set({ settingsTab: tab }),

    openDialog: (dialog) => set({ dialog, menu: null, palette: { open: false, seq: get().palette.seq }, templatePicker: { open: false, forNoteId: null } }),
    closeDialog: () => set({ dialog: null }),

    openMenu: (menu) => set({ menu }),
    closeMenu: () => set({ menu: null }),

    pushToast: (message, opts) => {
      const id = uid('toast')
      const toast: Toast = {
        id,
        message,
        kind: opts?.kind ?? 'info',
        actionLabel: opts?.actionLabel,
        onAction: opts?.onAction
      }
      set((s) => ({ toasts: [...s.toasts.slice(-2), toast] }))
      setTimeout(
        () => {
          set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }))
        },
        opts?.duration ?? 4000
      )
    },
    dismissToast: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),

    clearSelection: () => {
      const id = get().selectedNoteId
      set({ selectedIds: id ? [id] : [] })
    },

    selectAllVisible: () => {
      const s = get()
      if (s.view.type === 'templates') return
      const list = visibleNotes(s)
      if (list.length === 0) return
      set({ selectedIds: list.map((n) => n.id), selectedNoteId: s.selectedNoteId ?? list[0].id })
    },

    // ---------------- notes ----------------
    createNote: (opts = {}) => {
      const state = get()
      const now = Date.now()
      const view = state.view
      const asTemplate = opts.asTemplate ?? view.type === 'templates'

      let bookId: string
      if (asTemplate) {
        bookId = safeBookId(state.notebooks, state.settings.lastBookId)
      } else if (opts.bookId && state.notebooks.some((b) => b.id === opts.bookId)) {
        bookId = opts.bookId
      } else if (view.type === 'notebook') {
        bookId = view.id
      } else if (state.workspaceId) {
        bookId = state.workspaceId
      } else {
        const sel = state.notes.find((n) => n.id === state.selectedNoteId)
        const candidate = view.type === 'all' || view.type === 'pinned' || view.type === 'status' || view.type === 'tag' ? (sel && !sel.deletedAt && !sel.isTemplate ? sel.bookId : state.settings.lastBookId) : state.settings.lastBookId
        bookId = safeBookId(state.notebooks, candidate)
      }

      const note: Note = {
        id: uid('note'),
        title: opts.title ?? '',
        body: opts.body ?? '',
        bookId,
        tags: opts.tags ?? [],
        status: opts.status ?? (asTemplate ? 'none' : state.settings.defaultStatus),
        pinned: false,
        createdAt: now,
        updatedAt: now,
        deletedAt: null,
        ...(asTemplate ? { isTemplate: true } : {})
      }

      let nextView: View = view
      let nextWorkspace = state.workspaceId
      if (asTemplate) {
        nextView = { type: 'templates' }
      } else if (view.type === 'trash' || view.type === 'templates') {
        // A real note created while browsing templates lands in its notebook.
        nextView = { type: 'notebook', id: bookId }
        nextWorkspace = null
      } else if (view.type === 'tag' || view.type === 'status' || view.type === 'pinned' || state.search.trim()) {
        nextView = { type: 'notebook', id: bookId }
        if (nextWorkspace && !notebookTreeIds(state.notebooks, nextWorkspace).has(bookId)) nextWorkspace = null
      } else if (view.type === 'all' && nextWorkspace && !notebookTreeIds(state.notebooks, nextWorkspace).has(bookId)) {
        nextWorkspace = null
      }

      set({
        notes: [note, ...state.notes],
        view: nextView,
        workspaceId: nextWorkspace,
        search: '',
        searchGlobal: nextView.type === 'all' ? true : state.searchGlobal,
        selectedNoteId: asTemplate ? state.selectedNoteId : note.id,
        selectedIds: asTemplate ? state.selectedIds : [note.id],
        selectedTemplateKey: asTemplate ? `custom:${note.id}` : state.selectedTemplateKey,
        historyPast: state.selectedNoteId && !asTemplate && state.selectedNoteId !== note.id ? [...state.historyPast.slice(-49), state.selectedNoteId] : state.historyPast,
        historyFuture: [],
        focusRequest: { target: 'title', seq: nextSeq() },
        distractionFree: false,
        noteLinkPicker: null,
        settingsOpen: false,
        settings: asTemplate ? state.settings : { ...state.settings, lastBookId: bookId, lastNoteId: note.id }
      })

      return note.id
    },

    updateNote: (id, patch, opts) => {
      const state = get()
      if (!state.notes.some((n) => n.id === id)) return
      const touch = opts?.touch !== false
      const now = Date.now()
      set({
        notes: state.notes.map((n) => (n.id === id ? { ...n, ...patch, ...(touch ? { updatedAt: now } : {}) } : n))
      })
      const affectsList = 'status' in patch || 'tags' in patch || 'pinned' in patch || 'bookId' in patch
      if (affectsList) reconcileSelection()
    },

    togglePin: (id) => {
      const state = get()
      const note = state.notes.find((n) => n.id === id)
      if (!note) return
      const willPin = !note.pinned
      set({
        notes: state.notes.map((n) => (n.id === id ? { ...n, pinned: willPin, updatedAt: Date.now() } : n))
      })
      reconcileSelection()
      get().pushToast(willPin ? 'Pinned to top' : 'Unpinned note')
    },

    duplicateNote: (id) => {
      const state = get()
      const src = state.notes.find((n) => n.id === id)
      if (!src) return null
      const now = Date.now()
      const copy: Note = {
        ...src,
        id: uid('note'),
        title: src.isTemplate ? (src.title.trim() ? `${src.title} copy` : 'Untitled template') : src.title.trim() ? `${src.title} copy` : '',
        pinned: false,
        createdAt: now,
        updatedAt: now,
        deletedAt: null,
        trashedFromBookId: undefined,
        tags: [...src.tags]
      }
      const notes = [copy, ...state.notes]

      if (copy.isTemplate) {
        set({ notes, view: { type: 'templates' }, selectedTemplateKey: `custom:${copy.id}`, search: '', workspaceId: null, focusRequest: { target: 'title', seq: nextSeq() } })
        get().pushToast('Template duplicated')
        return copy.id
      }

      // Make sure the copy is visible in the current view.
      const probe: AppState = { ...state, notes, selectedNoteId: copy.id }
      let view = state.view
      let workspaceId = state.workspaceId
      let search = state.search
      const inList = visibleNotes(probe).some((n) => n.id === copy.id)
      if (!inList) {
        view = { type: 'notebook', id: copy.bookId }
        search = ''
        if (workspaceId && !notebookTreeIds(state.notebooks, workspaceId).has(copy.bookId)) workspaceId = null
      }
      set({
        notes,
        view,
        workspaceId,
        search,
        searchGlobal: view.type === 'all' ? state.searchGlobal : false,
        selectedNoteId: copy.id,
        selectedIds: [copy.id],
        historyPast: state.selectedNoteId ? [...state.historyPast.slice(-49), state.selectedNoteId] : state.historyPast,
        historyFuture: [],
        focusRequest: { target: 'title', seq: nextSeq() },
        distractionFree: false,
        settings: { ...state.settings, lastNoteId: copy.id }
      })
      get().pushToast('Note duplicated')
      return copy.id
    },

    trashNotes: (ids) => {
      const state = get()
      const idSet = new Set(ids.filter((id) => state.notes.some((n) => n.id === id && !n.deletedAt && !n.isTemplate)))
      if (idSet.size === 0) return
      const now = Date.now()
      const visibleBefore = visibleNotes(state)
      const notes = state.notes.map((n) => (idSet.has(n.id) ? { ...n, deletedAt: now, trashedFromBookId: n.bookId, pinned: false, updatedAt: now } : n))

      let nextSelected = state.selectedNoteId
      let selectedIds = state.selectedIds.filter((id) => !idSet.has(id))
      if (state.selectedNoteId && idSet.has(state.selectedNoteId)) {
        const idx = visibleBefore.findIndex((n) => n.id === state.selectedNoteId)
        const candidates = visibleBefore.filter((n) => !idSet.has(n.id))
        const pick = idx >= 0 ? candidates[Math.min(idx, Math.max(0, candidates.length - 1))] : candidates[0]
        nextSelected = candidates.length > 0 ? pick?.id ?? null : null
        selectedIds = nextSelected ? [nextSelected] : []
      }

      set({
        notes,
        selectedNoteId: nextSelected,
        selectedIds,
        ...(nextSelected ? { settings: { ...state.settings, lastNoteId: nextSelected } } : {})
      })

      const count = idSet.size
      get().pushToast(count === 1 ? 'Moved note to Trash' : `Moved ${count} notes to Trash`, {
        actionLabel: 'Undo',
        onAction: () => {
          const cur = get()
          const restored = cur.notes.map((n) =>
            idSet.has(n.id) && n.deletedAt === now
              ? { ...n, deletedAt: null, trashedFromBookId: undefined, bookId: n.trashedFromBookId && cur.notebooks.some((b) => b.id === n.trashedFromBookId) ? n.trashedFromBookId : n.bookId }
              : n
          )
          set({ notes: restored })
          cur.pushToast('Restored from Trash')
        }
      })
    },

    restoreNotes: (ids, bookId) => {
      const state = get()
      const idSet = new Set(ids.filter((id) => state.notes.some((n) => n.id === id && n.deletedAt !== null)))
      if (idSet.size === 0) return
      const now = Date.now()
      const notes = state.notes.map((n) => {
        if (!idSet.has(n.id)) return n
        const target = bookId ?? (n.trashedFromBookId && state.notebooks.some((b) => b.id === n.trashedFromBookId) ? n.trashedFromBookId : safeBookId(state.notebooks, n.bookId))
        return { ...n, deletedAt: null, trashedFromBookId: undefined, bookId: target, updatedAt: now }
      })
      set({ notes })
      reconcileSelection()
      get().pushToast(idSet.size === 1 ? 'Note restored' : `${idSet.size} notes restored`)
    },

    deleteNotesForever: (ids) => {
      const state = get()
      const idSet = new Set(ids)
      if (idSet.size === 0) return
      const notes = state.notes.filter((n) => !idSet.has(n.id))
      set({
        notes,
        historyPast: state.historyPast.filter((id) => !idSet.has(id)),
        historyFuture: state.historyFuture.filter((id) => !idSet.has(id))
      })
      reconcileSelection()
      get().pushToast(idSet.size === 1 ? 'Note deleted permanently' : `${idSet.size} notes deleted permanently`, { kind: 'info' })
    },

    emptyTrash: () => {
      const state = get()
      const trashed = state.notes.filter((n) => n.deletedAt !== null && !n.isTemplate).map((n) => n.id)
      if (trashed.length === 0) return
      const idSet = new Set(trashed)
      set({
        notes: state.notes.filter((n) => !idSet.has(n.id)),
        historyPast: state.historyPast.filter((id) => !idSet.has(id)),
        historyFuture: state.historyFuture.filter((id) => !idSet.has(id))
      })
      reconcileSelection()
      get().pushToast('Trash emptied')
    },

    moveNotesToBook: (ids, bookId) => {
      const state = get()
      if (!state.notebooks.some((b) => b.id === bookId)) return
      const idSet = new Set(ids.filter((id) => state.notes.some((n) => n.id === id && !n.deletedAt && !n.isTemplate)))
      if (idSet.size === 0) return
      const now = Date.now()
      set({
        notes: state.notes.map((n) => (idSet.has(n.id) ? { ...n, bookId, updatedAt: now } : n)),
        settings: { ...state.settings, lastBookId: bookId }
      })
      reconcileSelection()
      const name = state.notebooks.find((b) => b.id === bookId)?.name ?? 'notebook'
      get().pushToast(idSet.size === 1 ? `Moved to ${name}` : `Moved ${idSet.size} notes to ${name}`)
    },

    // ---------------- tags ----------------
    createTag: (name, color) => {
      const state = get()
      const trimmed = name.trim().replace(/^#+/, '')
      if (!trimmed) return null
      if (state.tags.some((t) => t.name.toLowerCase() === trimmed.toLowerCase())) {
        get().pushToast('A tag with that name already exists', { kind: 'error' })
        return null
      }
      const tag: Tag = {
        id: uid('tag'),
        name: trimmed,
        color: color ?? TAG_COLORS[state.tags.length % TAG_COLORS.length].value
      }
      set({ tags: [...state.tags, tag] })
      return tag.id
    },

    addTagToNote: (noteId, nameOrId) => {
      const state = get()
      const note = state.notes.find((n) => n.id === noteId)
      if (!note) return
      const trimmed = nameOrId.trim().replace(/^#+/, '')
      if (!trimmed) return
      let tags = state.tags
      let tag = tags.find((t) => t.id === trimmed) ?? tags.find((t) => t.name.toLowerCase() === trimmed.toLowerCase())
      if (!tag) {
        tag = { id: uid('tag'), name: trimmed, color: TAG_COLORS[tags.length % TAG_COLORS.length].value }
        tags = [...tags, tag]
      }
      if (note.tags.includes(tag.id)) return
      set({
        tags,
        notes: state.notes.map((n) => (n.id === noteId ? { ...n, tags: [...n.tags, tag!.id], updatedAt: Date.now() } : n))
      })
    },

    removeTagFromNote: (noteId, tagId) => {
      const state = get()
      set({
        notes: state.notes.map((n) => (n.id === noteId && n.tags.includes(tagId) ? { ...n, tags: n.tags.filter((t) => t !== tagId), updatedAt: Date.now() } : n))
      })
      reconcileSelection()
    },

    renameTag: (id, name) => {
      const trimmed = name.trim().replace(/^#+/, '')
      if (!trimmed) return
      const state = get()
      if (state.tags.some((t) => t.id !== id && t.name.toLowerCase() === trimmed.toLowerCase())) {
        get().pushToast('A tag with that name already exists', { kind: 'error' })
        return
      }
      set({ tags: state.tags.map((t) => (t.id === id ? { ...t, name: trimmed } : t)) })
    },

    setTagColor: (id, color) => set((s) => ({ tags: s.tags.map((t) => (t.id === id ? { ...t, color } : t)) })),

    deleteTag: (id) => {
      const state = get()
      const tag = state.tags.find((t) => t.id === id)
      if (!tag) return
      set({
        tags: state.tags.filter((t) => t.id !== id),
        notes: state.notes.map((n) => (n.tags.includes(id) ? { ...n, tags: n.tags.filter((t) => t !== id) } : n)),
        ...(state.view.type === 'tag' && state.view.id === id ? { view: { type: 'all' }, search: '', searchGlobal: true } : {})
      })
      reconcileSelection()
      get().pushToast(`Tag "${tag.name}" deleted`)
    },

    // ---------------- notebooks ----------------
    createNotebook: ({ name, parentId = null, icon = 'notebook' }) => {
      const state = get()
      const cleanName = name.trim() || 'New Notebook'
      const validParent = parentId && state.notebooks.some((b) => b.id === parentId) ? parentId : null
      const nb: Notebook = { id: uid('book'), name: cleanName, parentId: validParent, icon, createdAt: Date.now() }
      set({ notebooks: [...state.notebooks, nb], settings: { ...state.settings, lastBookId: nb.id, collapsedBooks: { ...state.settings.collapsedBooks, [validParent ?? '']: false } } })
      // Navigate to the new notebook (stay in workspace mode only when the parent lives inside it).
      const ws = state.workspaceId
      const wsIds = ws ? notebookTreeIds(state.notebooks, ws) : null
      setViewInternal({ type: 'notebook', id: nb.id }, ws && wsIds && validParent && wsIds.has(validParent) ? ws : null)
      return nb.id
    },

    renameNotebook: (id, name) => {
      const clean = name.trim()
      if (!clean) return
      set((s) => ({ notebooks: s.notebooks.map((b) => (b.id === id ? { ...b, name: clean } : b)) }))
    },

    setNotebookIcon: (id, icon) => set((s) => ({ notebooks: s.notebooks.map((b) => (b.id === id ? { ...b, icon } : b)) })),

    deleteNotebook: (id) => {
      const state = get()
      const nb = state.notebooks.find((b) => b.id === id)
      if (!nb) return
      const ids = notebookTreeIds(state.notebooks, id)
      const remaining = state.notebooks.filter((b) => !ids.has(b.id))
      const fallback = nb.parentId && remaining.some((b) => b.id === nb.parentId) ? nb.parentId : remaining.find((b) => b.parentId === null)?.id
      if (!fallback) {
        get().pushToast('At least one notebook is required', { kind: 'error' })
        return
      }
      const notes = state.notes.map((n) => {
        if (ids.has(n.bookId) && !n.isTemplate) return { ...n, bookId: fallback }
        if (n.trashedFromBookId && ids.has(n.trashedFromBookId)) return { ...n, trashedFromBookId: fallback }
        return n
      })
      const collapsed = { ...state.settings.collapsedBooks }
      for (const delId of ids) delete collapsed[delId]

      let view = state.view
      let workspaceId = state.workspaceId
      if (workspaceId && ids.has(workspaceId)) {
        workspaceId = null
        view = { type: 'notebook', id: fallback }
      } else if (view.type === 'notebook' && ids.has(view.id)) {
        view = { type: 'notebook', id: fallback }
      }
      set({
        notebooks: remaining,
        notes,
        view,
        workspaceId,
        search: '',
        selectedIds: [],
        settings: { ...state.settings, lastBookId: fallback, collapsedBooks: collapsed }
      })
      reconcileSelection()
      get().pushToast(`Deleted notebook "${nb.name}" · notes moved to ${remaining.find((b) => b.id === fallback)?.name ?? 'parent'}`)
    },

    toggleBookCollapsed: (id) =>
      set((s) => ({
        settings: {
          ...s.settings,
          collapsedBooks: { ...s.settings.collapsedBooks, [id]: !s.settings.collapsedBooks[id] }
        }
      })),

    // ---------------- templates ----------------
    selectTemplate: (key) => {
      const state = get()
      const entries = listAllTemplates(state.notes)
      if (!entries.some((e) => e.key === key)) return
      set({ selectedTemplateKey: key, selectedIds: [], menu: null, distractionFree: false })
    },

    applyTemplate: (noteId, templateKey) => {
      const state = get()
      const note = state.notes.find((n) => n.id === noteId)
      if (!note) return false
      const tpl = findTemplate(listAllTemplates(state.notes), templateKey)
      if (!tpl) return false

      const nowDate = new Date()
      const now = nowDate.getTime()
      let tags = state.tags
      let tagIds: string[] = []

      if (tpl.kind === 'custom' && tpl.noteId) {
        const srcNote = state.notes.find((n) => n.id === tpl.noteId)
        tagIds = srcNote ? srcNote.tags.filter((id) => tags.some((t) => t.id === id)) : []
      } else {
        for (const rawName of tpl.tags) {
          const name = rawName.trim()
          if (!name) continue
          let tag = tags.find((t) => t.name.toLowerCase() === name.toLowerCase())
          if (!tag) {
            tag = { id: uid('tag'), name, color: TAG_COLORS[tags.length % TAG_COLORS.length].value }
            tags = [...tags, tag]
          }
          tagIds.push(tag.id)
        }
      }

      let rawTitle: string
      if (tpl.kind === 'custom' && tpl.noteId) {
        const srcNote = state.notes.find((n) => n.id === tpl.noteId)
        rawTitle = srcNote?.title.trim() ? srcNote.title : tpl.name
      } else {
        rawTitle = BUILTIN_TEMPLATES.find((t) => t.id === tpl.id)?.newTitle ?? tpl.name
      }

      const titleIsEmpty = note.title.trim() === ''
      const newTitle = titleIsEmpty ? processTemplateText(rawTitle, { now: nowDate }).replace(/\s+/g, ' ').trim() : note.title
      const processedBody = processTemplateText(tpl.body, { title: newTitle || tpl.name, now: nowDate })
      const mergedTags = Array.from(new Set([...note.tags, ...tagIds]))
      const mergedStatus: NoteStatus = note.status !== 'none' ? note.status : tpl.status && validStatus(tpl.status) ? tpl.status : 'none'

      const recent = [templateKey, ...state.settings.recentTemplates.filter((k) => k !== templateKey)].slice(0, 6)
      set({
        tags,
        notes: state.notes.map((n) =>
          n.id === noteId
            ? { ...n, title: newTitle, body: processedBody, tags: mergedTags, status: mergedStatus, updatedAt: now }
            : n
        ),
        settings: { ...state.settings, recentTemplates: recent }
      })
      return true
    },

    createNoteFromTemplate: (templateKey, bookId) => {
      const state = get()
      const entries = listAllTemplates(state.notes)
      const tpl = findTemplate(entries, templateKey)
      if (!tpl) return null
      const id = get().createNote({ bookId, asTemplate: false })
      const ok = get().applyTemplate(id, templateKey)
      if (!ok) {
        set({ notes: get().notes.filter((n) => n.id !== id) })
        return null
      }
      set({ focusRequest: { target: 'editor', seq: nextSeq() } })
      return id
    },

    forkBuiltinTemplate: (templateKey) => {
      const state = get()
      const tpl = findTemplate(listAllTemplates(state.notes), templateKey)
      if (!tpl || tpl.kind !== 'builtin') return null
      let tags = state.tags
      const tagIds: string[] = []
      for (const rawName of tpl.tags) {
        const name = rawName.trim()
        if (!name) continue
        let tag = tags.find((t) => t.name.toLowerCase() === name.toLowerCase())
        if (!tag) {
          tag = { id: uid('tag'), name, color: TAG_COLORS[tags.length % TAG_COLORS.length].value }
          tags = [...tags, tag]
        }
        tagIds.push(tag.id)
      }
      const now = Date.now()
      const note: Note = {
        id: uid('note'),
        title: tpl.name,
        body: tpl.body,
        bookId: safeBookId(state.notebooks, state.settings.lastBookId),
        tags: tagIds,
        status: tpl.status,
        pinned: false,
        createdAt: now,
        updatedAt: now,
        deletedAt: null,
        isTemplate: true
      }
      set({
        notes: [note, ...state.notes],
        tags,
        view: { type: 'templates' },
        workspaceId: null,
        search: '',
        selectedTemplateKey: `custom:${note.id}`,
        focusRequest: { target: 'title', seq: nextSeq() },
        distractionFree: false
      })
      get().pushToast('Saved as a custom template — the built-in one is untouched')
      return note.id
    },

    deleteTemplate: (noteId) => {
      const state = get()
      const target = state.notes.find((n) => n.id === noteId && n.isTemplate)
      if (!target) return
      const notes = state.notes.filter((n) => n.id !== noteId)
      const remaining = listAllTemplates(notes)
      const nextKey =
        state.selectedTemplateKey === `custom:${noteId}` ? (remaining[0]?.key ?? null) : state.selectedTemplateKey
      set({ notes, selectedTemplateKey: nextKey })
      get().pushToast(`Deleted template "${target.title.trim() || 'Untitled'}"`)
    },

    // ---------------- settings ----------------
    updateSettings: (patch) => set((s) => ({ settings: { ...s.settings, ...patch } })),

    setTheme: (themeId) => {
      const state = get()
      const theme = getTheme(themeId)
      set({
        settings: {
          ...state.settings,
          themeId: theme.id,
          lastThemeByAppearance: { ...state.settings.lastThemeByAppearance, [theme.appearance]: theme.id }
        }
      })
    },

    toggleAppearance: () => {
      const state = get()
      const current = getTheme(state.settings.themeId)
      const target = current.appearance === 'dark' ? 'light' : 'dark'
      const remembered = getTheme(state.settings.lastThemeByAppearance[target])
      const chosen = remembered.appearance === target ? remembered : THEMES.find((t) => t.appearance === target) ?? current
      get().setTheme(chosen.id)
      get().pushToast(`Theme: ${chosen.name}`)
    },

    // ---------------- data ----------------
    importBackup: (data) => {
      get().hydrate({ data })
      get().pushToast('Backup restored', { kind: 'success' })
    },

    resetToDemo: () => {
      get().hydrate({ data: createSeedData() })
      get().pushToast('Workspace reset to the demo content', { kind: 'success' })
    },

    importMarkdownFiles: (files) => {
      if (files.length === 0) return
      const state = get()
      const now = Date.now()
      let notebooks = state.notebooks
      let imported = notebooks.find((b) => b.name === 'Imported' && b.parentId === null)
      if (!imported) {
        imported = { id: uid('book'), name: 'Imported', parentId: null, icon: 'file-input', createdAt: now }
        notebooks = [...notebooks, imported]
      }
      const newNotes: Note[] = files.map((f, i) => {
        let title = f.name.replace(/\.(md|markdown|mdx|txt)$/i, '')
        let body = f.content.replace(/\r\n/g, '\n')
        const fm = body.match(/^---\s*\n([\s\S]*?)\n---\s*\n?/)
        const fmTitle = fm ? fm[1].match(/^title:\s*["']?(.+?)["']?\s*$/m)?.[1]?.trim() ?? null : null
        if (fm) body = body.slice(fm[0].length)
        if (fmTitle) {
          // YAML frontmatter wins over the first heading, which stays in the body.
          title = fmTitle
        } else {
          const h1 = body.match(/^\s*#\s+(.+?)\s*\n+/)
          if (h1) {
            title = h1[1].trim()
            body = body.slice(h1[0].length)
          }
        }
        return {
          id: uid('note'),
          title: title.trim() || 'Untitled',
          body: body.trimStart(),
          bookId: imported!.id,
          tags: [],
          status: 'none',
          pinned: false,
          createdAt: now + i,
          updatedAt: now + i,
          deletedAt: null
        }
      })
      const first = newNotes[0].id
      set({
        notebooks,
        notes: [...newNotes.reverse(), ...state.notes],
        tags: state.tags,
        view: { type: 'notebook', id: imported.id },
        workspaceId: null,
        search: '',
        searchGlobal: false,
        selectedNoteId: first,
        selectedIds: [first],
        historyPast: state.selectedNoteId ? [...state.historyPast.slice(-49), state.selectedNoteId] : state.historyPast,
        historyFuture: [],
        distractionFree: false,
        settings: { ...state.settings, lastBookId: imported.id, lastNoteId: first }
      })
      get().pushToast(`Imported ${files.length} note${files.length === 1 ? '' : 's'} into "${imported.name}"`, { kind: 'success' })
    }
  }
})
