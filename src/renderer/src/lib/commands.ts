import { THEMES } from '../data/themes'
import { useStore } from '../store/useStore'
import { copyNoteLink, copyNoteMarkdown, exportBackup, exportNote, chooseImportBackup, importMarkdownFiles, copyText } from './actions'
import { applyFormat, type FormatKind } from './editorBridge'
import { platform } from './platform'
import { saveNow } from './persistence'

export interface AppCommand {
  id: string
  title: string
  category: string
  /** Extra words that fuzzy search should consider (never displayed). */
  keywords?: string
  run: () => void
  enabled?: () => boolean
}

const liveSelectedIds = (): string[] => {
  const s = useStore.getState()
  const ids = (s.selectedIds.length > 1 ? s.selectedIds : s.selectedNoteId ? [s.selectedNoteId] : []).filter((id) => {
    const n = s.notes.find((x) => x.id === id)
    return !!n && !n.deletedAt && !n.isTemplate
  })
  return ids
}

const trashSelectedIds = (): string[] => {
  const s = useStore.getState()
  return (s.selectedIds.length > 0 ? s.selectedIds : s.selectedNoteId ? [s.selectedNoteId] : []).filter((id) => {
    const n = s.notes.find((x) => x.id === id)
    return !!n && n.deletedAt !== null && !n.isTemplate
  })
}

const anySelected = (): boolean => Boolean(useStore.getState().selectedNoteId)

function editorCmd(id: string, title: string, kind: FormatKind, keywords = ''): AppCommand {
  return {
    id,
    title,
    category: 'Editor',
    keywords,
    run: () => {
      applyFormat(kind)
    },
    enabled: () => Boolean(useStore.getState().selectedNoteId) && useStore.getState().view.type !== 'templates'
  }
}

function buildCommands(): AppCommand[] {
  const cmds: AppCommand[] = [
    // ---------------- Notes ----------------
    {
      id: 'note:new',
      title: 'New Note',
      category: 'Notes',
      keywords: 'create add write',
      run: () => {
        useStore.getState().createNote()
      }
    },
    {
      id: 'note:pin',
      title: 'Pin / Unpin Note',
      category: 'Notes',
      keywords: 'favorite star top',
      run: () => {
        const s = useStore.getState()
        if (s.view.type === 'templates') {
          if (s.selectedTemplateKey?.startsWith('custom:')) s.togglePin(s.selectedTemplateKey.slice('custom:'.length))
          return
        }
        if (s.selectedNoteId) s.togglePin(s.selectedNoteId)
      },
      enabled: anySelected
    },
    {
      id: 'note:duplicate',
      title: 'Duplicate Note',
      category: 'Notes',
      keywords: 'copy clone',
      run: () => {
        const s = useStore.getState()
        if (s.view.type === 'templates') {
          if (s.selectedTemplateKey?.startsWith('custom:')) s.duplicateNote(s.selectedTemplateKey.slice('custom:'.length))
          return
        }
        if (s.selectedNoteId) s.duplicateNote(s.selectedNoteId)
      },
      enabled: anySelected
    },
    {
      id: 'note:move',
      title: 'Move Note to Notebook…',
      category: 'Notes',
      keywords: 'file organize folder',
      run: () => {
        const ids = liveSelectedIds()
        if (ids.length === 0) return
        useStore.getState().openDialog({ kind: 'move-notes', ids, mode: 'move' })
      },
      enabled: () => liveSelectedIds().length > 0
    },
    {
      id: 'note:template-picker',
      title: 'Use Template…',
      category: 'Notes',
      keywords: 'apply insert boilerplate',
      run: () => {
        const s = useStore.getState()
        if (s.view.type === 'templates') return
        s.openTemplatePicker()
      },
      enabled: () => liveSelectedIds().length > 0
    },
    {
      id: 'note:copy-link',
      title: 'Copy Note Link',
      category: 'Notes',
      keywords: 'share reference url',
      run: () => {
        void copyNoteLink()
      },
      enabled: anySelected
    },
    {
      id: 'note:copy-markdown',
      title: 'Copy Note as Markdown',
      category: 'Notes',
      keywords: 'clipboard export text',
      run: () => {
        void copyNoteMarkdown()
      },
      enabled: anySelected
    },
    {
      id: 'note:export-md',
      title: 'Export Note as Markdown…',
      category: 'Notes',
      keywords: 'save file download',
      run: () => {
        const id = useStore.getState().selectedNoteId
        if (id) void exportNote(id, 'md')
      },
      enabled: anySelected
    },
    {
      id: 'note:export-html',
      title: 'Export Note as HTML…',
      category: 'Notes',
      keywords: 'save file download web',
      run: () => {
        const id = useStore.getState().selectedNoteId
        if (id) void exportNote(id, 'html')
      },
      enabled: anySelected
    },
    {
      id: 'note:trash',
      title: 'Move Note to Trash',
      category: 'Notes',
      keywords: 'delete remove bin',
      run: () => {
        const s = useStore.getState()
        if (s.view.type === 'trash') {
          const ids = trashSelectedIds()
          if (ids.length > 0) s.openDialog({ kind: 'confirm-delete-forever', ids })
          return
        }
        const ids = liveSelectedIds()
        if (ids.length > 0) s.trashNotes(ids)
      },
      enabled: () => liveSelectedIds().length > 0 || useStore.getState().view.type === 'trash'
    },
    {
      id: 'note:restore',
      title: 'Restore Note from Trash',
      category: 'Notes',
      keywords: 'undelete recover',
      run: () => {
        const ids = trashSelectedIds()
        if (ids.length > 0) useStore.getState().restoreNotes(ids)
      },
      enabled: () => useStore.getState().view.type === 'trash' && trashSelectedIds().length > 0
    },
    {
      id: 'note:restore-to',
      title: 'Restore Note to Notebook…',
      category: 'Notes',
      keywords: 'undelete recover move',
      run: () => {
        const ids = trashSelectedIds()
        if (ids.length > 0) useStore.getState().openDialog({ kind: 'move-notes', ids, mode: 'restore' })
      },
      enabled: () => useStore.getState().view.type === 'trash' && trashSelectedIds().length > 0
    },
    {
      id: 'note:delete-forever',
      title: 'Delete Note Permanently…',
      category: 'Notes',
      keywords: 'destroy purge remove',
      run: () => {
        const ids = trashSelectedIds()
        if (ids.length > 0) useStore.getState().openDialog({ kind: 'confirm-delete-forever', ids })
      },
      enabled: () => useStore.getState().view.type === 'trash' && trashSelectedIds().length > 0
    },
    {
      id: 'note:empty-trash',
      title: 'Empty Trash…',
      category: 'Notes',
      keywords: 'purge clear bin',
      run: () => {
        useStore.getState().openDialog({ kind: 'confirm-empty-trash' })
      },
      enabled: () => useStore.getState().notes.some((n) => n.deletedAt !== null && !n.isTemplate)
    },
    {
      id: 'note:select-all',
      title: 'Select All Notes in List',
      category: 'Notes',
      keywords: 'multi selection bulk',
      run: () => {
        useStore.getState().selectAllVisible()
      },
      enabled: () => useStore.getState().view.type !== 'templates'
    },
    {
      id: 'note:clear-selection',
      title: 'Clear Multi-selection',
      category: 'Notes',
      keywords: 'deselect single',
      run: () => {
        useStore.getState().clearSelection()
      },
      enabled: () => useStore.getState().selectedIds.length > 1
    },

    // ---------------- Templates ----------------
    {
      id: 'note:new-template',
      title: 'New Custom Template',
      category: 'Templates',
      keywords: 'boilerplate create',
      run: () => {
        const s = useStore.getState()
        s.createNote({ asTemplate: true, title: '', body: '' })
      }
    },
    {
      id: 'note:fork-template',
      title: 'Customize Current Built-in Template',
      category: 'Templates',
      keywords: 'fork copy customize',
      run: () => {
        const s = useStore.getState()
        if (s.view.type === 'templates' && s.selectedTemplateKey?.startsWith('builtin:')) {
          s.forkBuiltinTemplate(s.selectedTemplateKey)
        }
      },
      enabled: () => useStore.getState().view.type === 'templates' && Boolean(useStore.getState().selectedTemplateKey?.startsWith('builtin:'))
    },

    // ---------------- Notebooks & navigation ----------------
    {
      id: 'app:new-notebook',
      title: 'New Notebook…',
      category: 'Notebooks',
      keywords: 'folder create book',
      run: () => {
        const s = useStore.getState()
        const parentId = s.view.type === 'notebook' ? s.view.id : (s.workspaceId ?? null)
        s.openDialog({ kind: 'new-notebook', parentId })
      }
    },
    {
      id: 'nav:palette',
      title: 'Toggle Telescope',
      category: 'Navigation',
      keywords: 'command palette fuzzy finder search',
      run: () => {
        const s = useStore.getState()
        if (s.palette.open) s.closePalette()
        else s.openPalette()
      }
    },
    {
      id: 'nav:run-command',
      title: 'Run Command…',
      category: 'Navigation',
      keywords: 'telescope palette',
      run: () => useStore.getState().openPalette({ prefix: '>' })
    },
    {
      id: 'nav:go-notebook',
      title: 'Go to Notebook or Workspace…',
      category: 'Navigation',
      keywords: 'telescope jump notebook',
      run: () => useStore.getState().openPalette({ prefix: 'b' })
    },
    {
      id: 'nav:search-tags',
      title: 'Search Tags…',
      category: 'Navigation',
      keywords: 'telescope filter tag',
      run: () => useStore.getState().openPalette({ prefix: 't' })
    },
    {
      id: 'nav:toc',
      title: 'Go to Heading…',
      category: 'Navigation',
      keywords: 'telescope outline table of contents toc',
      run: () => useStore.getState().openPalette({ prefix: '#' }),
      enabled: () => Boolean(useStore.getState().selectedNoteId) && useStore.getState().view.type !== 'templates'
    },
    {
      id: 'nav:themes',
      title: 'Switch Theme…',
      category: 'Navigation',
      keywords: 'telescope appearance color theme',
      run: () => useStore.getState().openPalette({ prefix: 'h' })
    },
    {
      id: 'nav:back',
      title: 'Back',
      category: 'Navigation',
      keywords: 'history previous note',
      run: () => useStore.getState().goBack(),
      enabled: () => useStore.getState().historyPast.length > 0
    },
    {
      id: 'nav:forward',
      title: 'Forward',
      category: 'Navigation',
      keywords: 'history next note',
      run: () => useStore.getState().goForward(),
      enabled: () => useStore.getState().historyFuture.length > 0
    },
    {
      id: 'nav:all-notes',
      title: 'All Notes',
      category: 'Navigation',
      keywords: 'go view list every',
      run: () => useStore.getState().setView({ type: 'all' })
    },
    {
      id: 'nav:pinned',
      title: 'Pinned Notes',
      category: 'Navigation',
      keywords: 'go view starred favorites',
      run: () => useStore.getState().setView({ type: 'pinned' })
    },
    {
      id: 'nav:templates',
      title: 'Templates',
      category: 'Navigation',
      keywords: 'go view boilerplate',
      run: () => useStore.getState().setView({ type: 'templates' })
    },
    {
      id: 'nav:trash',
      title: 'Trash',
      category: 'Navigation',
      keywords: 'go view deleted bin',
      run: () => useStore.getState().setView({ type: 'trash' })
    },
    {
      id: 'nav:workspace-exit',
      title: 'Exit Workspace',
      category: 'Navigation',
      keywords: 'leave focus notebook workspace',
      run: () => useStore.getState().exitWorkspace(),
      enabled: () => Boolean(useStore.getState().workspaceId)
    },

    // ---------------- View ----------------
    {
      id: 'view:mode-edit',
      title: 'Editor Mode',
      category: 'View',
      keywords: 'edit write markdown mode',
      run: () => useStore.getState().setEditorMode('edit'),
      enabled: () => useStore.getState().view.type !== 'templates'
    },
    {
      id: 'view:toggle-preview',
      title: 'Toggle Editor / Preview',
      category: 'View',
      keywords: 'preview render eye mode',
      run: () => useStore.getState().toggleEditorPreview(),
      enabled: () => useStore.getState().view.type !== 'templates'
    },
    {
      id: 'view:split',
      title: 'Toggle Side-by-Side Preview',
      category: 'View',
      keywords: 'split columns side by side mode',
      run: () => useStore.getState().toggleSplitPreview(),
      enabled: () => useStore.getState().view.type !== 'templates'
    },
    {
      id: 'view:mode-preview',
      title: 'Preview Mode',
      category: 'View',
      keywords: 'rendered read view mode',
      run: () => useStore.getState().setEditorMode('preview'),
      enabled: () => useStore.getState().view.type !== 'templates'
    },
    {
      id: 'view:toggle-appearance',
      title: 'Toggle Light / Dark Theme',
      category: 'View',
      keywords: 'appearance dark light mode night day',
      run: () => useStore.getState().toggleAppearance()
    },
    {
      id: 'nav:toggle-sidebar',
      title: 'Toggle Sidebar',
      category: 'View',
      keywords: 'hide show panel left',
      run: () => useStore.getState().toggleSidebar()
    },
    {
      id: 'nav:distraction-free',
      title: 'Distraction-Free Mode',
      category: 'View',
      keywords: 'zen focus writing fullscreen',
      run: () => useStore.getState().toggleDistractionFree(),
      enabled: () => useStore.getState().selectedNoteId !== null || useStore.getState().view.type === 'templates'
    },
    {
      id: 'search:focus',
      title: 'Find Notes…',
      category: 'Search',
      keywords: 'filter search list',
      run: () => {
        const s = useStore.getState()
        if (s.settingsOpen) s.closeSettings()
        if (s.palette.open || s.dialog || s.templatePicker.open) return
        s.requestFocus('search')
      }
    },
    {
      id: 'search:global',
      title: 'Search All Notes',
      category: 'Search',
      keywords: 'filter everywhere global',
      run: () => {
        const s = useStore.getState()
        if (s.view.type !== 'all' || s.settingsOpen) {
          s.setView({ type: 'all' })
          s.pushToast('Searching all notes')
        }
        useStore.getState().setSearchGlobal(true)
        useStore.getState().requestFocus('search')
      }
    },

    // ---------------- Editor formatting ----------------
    editorCmd('editor:bold', 'Bold', 'bold', 'strong **'),
    editorCmd('editor:italic', 'Italic', 'italic', 'emphasis *'),
    editorCmd('editor:strike', 'Strikethrough', 'strike', 'delete ~~'),
    editorCmd('editor:code', 'Inline Code', 'code', 'monospace backtick'),
    editorCmd('editor:codeblock', 'Code Block', 'codeblock', 'fence ```'),
    editorCmd('editor:link', 'Insert Link', 'link', 'url hyperlink'),
    editorCmd('editor:h1', 'Heading 1', 'h1', 'title #'),
    editorCmd('editor:h2', 'Heading 2', 'h2', 'subtitle ##'),
    editorCmd('editor:h3', 'Heading 3', 'h3', '###'),
    editorCmd('editor:h4', 'Heading 4', 'h4', '####'),
    editorCmd('editor:ul', 'Bullet List', 'ul', 'unordered -'),
    editorCmd('editor:ol', 'Numbered List', 'ol', 'ordered 1.'),
    editorCmd('editor:task', 'Task List', 'task', 'todo checkbox'),
    editorCmd('editor:quote', 'Blockquote', 'quote', '>'),
    editorCmd('editor:hr', 'Horizontal Rule', 'hr', 'divider line ---'),

    // ---------------- Preferences & data ----------------
    {
      id: 'prefs:open',
      title: 'Preferences…',
      category: 'Application',
      keywords: 'settings options configure',
      run: () => {
        const s = useStore.getState()
        if (s.settingsOpen) s.closeSettings()
        else s.openSettings()
      }
    },
    {
      id: 'prefs:general',
      title: 'Preferences: General',
      category: 'Application',
      keywords: 'settings default notebook sort',
      run: () => useStore.getState().openSettings('general')
    },
    {
      id: 'prefs:appearance',
      title: 'Preferences: Appearance',
      category: 'Application',
      keywords: 'settings theme font colors',
      run: () => useStore.getState().openSettings('appearance')
    },
    {
      id: 'prefs:editing',
      title: 'Preferences: Editing',
      category: 'Application',
      keywords: 'settings spellcheck editor',
      run: () => useStore.getState().openSettings('editing')
    },
    {
      id: 'prefs:keymap',
      title: 'Preferences: Keymap',
      category: 'Application',
      keywords: 'settings shortcuts keys',
      run: () => useStore.getState().openSettings('keymap')
    },
    {
      id: 'prefs:data',
      title: 'Preferences: Data & Backup',
      category: 'Application',
      keywords: 'settings storage export import file',
      run: () => useStore.getState().openSettings('data')
    },
    {
      id: 'app:settings-about',
      title: 'About Inkwell',
      category: 'Application',
      keywords: 'version info credits',
      run: () => useStore.getState().openSettings('about')
    },
    {
      id: 'app:backup-export',
      title: 'Export Backup…',
      category: 'Data',
      keywords: 'save json export copy',
      run: () => {
        void exportBackup()
      }
    },
    {
      id: 'app:backup-import',
      title: 'Import Backup…',
      category: 'Data',
      keywords: 'restore json load',
      run: () => {
        void chooseImportBackup()
      }
    },
    {
      id: 'app:import-markdown',
      title: 'Import Markdown Files…',
      category: 'Data',
      keywords: 'load md files notes',
      run: () => {
        void importMarkdownFiles()
      }
    },
    {
      id: 'data:open-folder',
      title: 'Open Data Folder',
      category: 'Data',
      keywords: 'reveal finder storage file',
      run: () => {
        void platform.openDataFolder()
      }
    },
    {
      id: 'data:copy-path',
      title: 'Copy Data File Path',
      category: 'Data',
      keywords: 'clipboard storage location',
      run: () => {
        void platform.getDataPath().then(async (p) => {
          const ok = await copyText(p)
          useStore.getState().pushToast(ok ? 'Data folder path copied' : 'Could not copy the path', { kind: ok ? 'info' : 'error' })
        })
      }
    },
    {
      id: 'app:reset-demo',
      title: 'Reset Workspace to Demo Content…',
      category: 'Data',
      keywords: 'clear wipe factory fresh sample',
      run: () => useStore.getState().openDialog({ kind: 'confirm-reset-demo' })
    },
    {
      id: 'app:save',
      title: 'Save Now',
      category: 'Application',
      keywords: 'write disk flush autosave',
      run: () => {
        void saveNow().then(() => {
          const s = useStore.getState()
          if (s.saveState === 'error') s.pushToast('Could not save — check disk permissions', { kind: 'error' })
          else s.pushToast('Workspace saved', { kind: 'success', duration: 1800 })
        })
      }
    },
    {
      id: 'app:inkdrop-docs',
      title: 'Open Inkdrop Documentation (Reference)',
      category: 'Help',
      keywords: 'help docs reference original',
      run: () => {
        void platform.openExternal('https://docs.inkdrop.app/reference/main-user-interface')
      }
    }
  ]

  for (const theme of THEMES) {
    cmds.push({
      id: `theme:${theme.id}`,
      title: `Theme: ${theme.name}`,
      category: 'Theme',
      keywords: `${theme.appearance} theme color scheme`,
      run: () => {
        const s = useStore.getState()
        s.setTheme(theme.id)
        s.pushToast(`Theme: ${theme.name}`)
      }
    })
  }

  return cmds
}

export const COMMANDS: AppCommand[] = buildCommands()

const commandMap = new Map(COMMANDS.map((c) => [c.id, c]))

export function getCommand(id: string): AppCommand | undefined {
  return commandMap.get(id)
}

/** Runs a command by id. Returns false when the id is unknown. */
export function runCommand(id: string): boolean {
  const cmd = commandMap.get(id)
  if (!cmd) {
    console.warn('[inkwell] unknown command', id)
    return false
  }
  try {
    cmd.run()
  } catch (err) {
    console.error('[inkwell] command failed', id, err)
    useStore.getState().pushToast(`Command failed: ${cmd.title}`, { kind: 'error' })
  }
  return true
}
