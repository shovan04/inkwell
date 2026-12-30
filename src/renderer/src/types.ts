export type NoteStatus = 'none' | 'active' | 'onHold' | 'completed' | 'dropped'
export type EditorMode = 'edit' | 'split' | 'preview'
export type ThemeAppearance = 'dark' | 'light'

export interface Notebook {
  id: string
  name: string
  parentId: string | null
  icon: string
  createdAt: number
}

export interface Tag {
  id: string
  name: string
  color: string
}

export interface Note {
  id: string
  title: string
  body: string
  bookId: string
  tags: string[]
  status: NoteStatus
  pinned: boolean
  createdAt: number
  updatedAt: number
  deletedAt: number | null
  trashedFromBookId?: string | null
  isTemplate?: boolean
}

export interface Settings {
  themeId: string
  lastThemeByAppearance: Record<ThemeAppearance, string>
  editorMode: EditorMode
  editorFont: 'mono' | 'sans' | 'serif'
  editorFontSize: number
  editorLineHeight: number
  showLineNumbers: boolean
  lineWrapping: boolean
  showToolbar: boolean
  spellcheck: boolean
  defaultStatus: NoteStatus
  recentTemplates: string[]
  lastBookId: string
  lastNoteId: string | null
  collapsedBooks: Record<string, boolean>
  sortOrder: 'updated' | 'created' | 'title'
  sidebarVisible: boolean
}

export interface PersistedData {
  notebooks: Notebook[]
  tags: Tag[]
  notes: Note[]
  settings: Settings
}

export type View =
  | { type: 'all' }
  | { type: 'pinned' }
  | { type: 'templates' }
  | { type: 'trash' }
  | { type: 'notebook'; id: string }
  | { type: 'status'; status: NoteStatus }
  | { type: 'tag'; id: string }

export type SettingsTab = 'general' | 'appearance' | 'editing' | 'keymap' | 'data' | 'about'

export interface Toast {
  id: string
  message: string
  kind: 'info' | 'success' | 'error'
  actionLabel?: string
  onAction?: () => void
}

export type DialogState =
  | { kind: 'new-notebook'; parentId: string | null }
  | { kind: 'rename-notebook'; id: string }
  | { kind: 'delete-notebook'; id: string }
  | { kind: 'new-tag' }
  | { kind: 'rename-tag'; id: string }
  | { kind: 'delete-tag'; id: string }
  | { kind: 'confirm-empty-trash' }
  | { kind: 'confirm-delete-forever'; ids: string[] }
  | { kind: 'confirm-import-backup'; data: PersistedData; path: string }
  | { kind: 'confirm-reset-demo' }
  | { kind: 'move-notes'; ids: string[]; mode: 'move' | 'restore' }

export interface BuiltinTemplate {
  id: string
  name: string
  category: string
  description: string
  tags: string[]
  status: NoteStatus
  /** Title for the created note. Defaults to the template name. Supports {{date}}, {{time}}, {{datetime}}. */
  newTitle?: string
  body: string
}

export type TemplateRef = { kind: 'builtin'; id: string } | { kind: 'custom'; noteId: string }

export interface TemplateEntry {
  /** Stable key used in menus and "recent templates": `builtin:<id>` or `custom:<noteId>` */
  key: string
  kind: 'builtin' | 'custom'
  id: string
  name: string
  category: string
  description: string
  tags: string[]
  status: NoteStatus
  body: string
  noteId?: string
}

export interface AppInfo {
  version: string
  electron: string
  chrome: string
  node: string
  platform: string
  dataDir: string
  packaged: boolean
}

import type { LucideIcon } from 'lucide-react'

export interface TOCItem {
  line: number
  level: number
  text: string
  kind: 'heading' | 'task'
  checked?: boolean
}

export interface MenuItemDef {
  label?: string
  icon?: LucideIcon
  onClick?: () => void
  danger?: boolean
  disabled?: boolean
  separator?: boolean
  hint?: string
  /** Shows a check mark after the label. */
  checked?: boolean
  /** Renders a colored dot before the label (statuses, tags). */
  dotColor?: string
  /** Renders a row of color swatches instead of a normal clickable item. */
  swatches?: string[]
  swatchActive?: string
  onSwatch?: (color: string) => void
}

export interface FocusRequest {
  target: 'title' | 'editor' | 'search'
  seq: number
}
