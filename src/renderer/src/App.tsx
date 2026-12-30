import { useEffect, type ReactNode } from 'react'
import { PanelLeftOpen, X } from 'lucide-react'
import { useStore } from './store/useStore'
import { getTheme, themeToCssVars } from './data/themes'
import { detectPlatform, platform } from './lib/platform'
import { runCommand, getCommand } from './lib/commands'
import { getActiveEditorView } from './lib/editorBridge'
import { shortcutLabel } from './lib/shortcuts'
import { Sidebar } from './components/Sidebar'
import { NoteList } from './components/NoteList'
import { EditorPane } from './components/EditorPane'
import { TemplatesView } from './components/TemplatesView'
import { SettingsView } from './components/SettingsView'
import { CommandPalette } from './components/CommandPalette'
import { TemplatePicker } from './components/TemplatePicker'
import { ContextMenu } from './components/ContextMenu'
import { Dialogs } from './components/Dialogs'
import { Toasts } from './components/Toasts'
import { NoteLinkPicker } from './components/NoteLinkPicker'

function BrandMark({ size = 56 }: { size?: number }): ReactNode {
  return (
    <svg width={size} height={size} viewBox="0 0 48 48" fill="none" aria-hidden="true">
      <rect x="6" y="6" width="36" height="36" rx="10" fill="var(--accent)" />
      <path d="M16 31.5c3.5 0 5-2 5-6.5V15h3v13.5c0 4-2.5 6.5-7 6.5h-1v-3.5z" fill="var(--accent-contrast)" />
      <circle cx="30.5" cy="20" r="2.6" fill="var(--accent-contrast)" />
      <path d="M27.5 29.5c2.6 1.3 5.4 1 7.5-.8" stroke="var(--accent-contrast)" strokeWidth="2.6" strokeLinecap="round" />
    </svg>
  )
}

function Splash(): ReactNode {
  return (
    <div className="splash">
      <BrandMark size={60} />
      <div className="splash-name">Inkwell</div>
      <div className="splash-text">Opening your notebook…</div>
    </div>
  )
}

/** Applies the active theme's CSS variables and keeps the native window chrome in sync. */
function useThemeSync(): void {
  const themeId = useStore((s) => s.settings.themeId)
  useEffect(() => {
    const theme = getTheme(themeId)
    const root = document.documentElement
    const vars = themeToCssVars(theme)
    for (const [key, value] of Object.entries(vars)) root.style.setProperty(key, value)
    root.dataset.appearance = theme.appearance
    root.dataset.theme = theme.id
    root.style.colorScheme = theme.appearance
    void platform.setWindowAppearance({ bg: theme.editor, appearance: theme.appearance })
  }, [themeId])
}

/** Keeps document.title in sync without re-rendering the whole app on every title keystroke. */
function DocumentTitle(): null {
  const title = useStore((s) => {
    if (s.settingsOpen) return 'Preferences — Inkwell'
    if (s.view.type === 'templates') return 'Templates — Inkwell'
    if (s.view.type === 'trash') return 'Trash — Inkwell'
    const n = s.notes.find((x) => x.id === s.selectedNoteId && !x.isTemplate)
    if (!n) return 'Inkwell'
    const t = n.title.trim()
    return t ? `${t} — Inkwell` : 'Untitled — Inkwell'
  })
  useEffect(() => {
    document.title = title
  }, [title])
  return null
}

function focusById(id: string, select = false): boolean {
  const el = document.getElementById(id) as HTMLInputElement | HTMLTextAreaElement | HTMLElement | null
  if (!el) return false
  el.focus()
  if (select && 'select' in el && typeof (el as HTMLInputElement).select === 'function') {
    try {
      ;(el as HTMLInputElement).select()
    } catch {
      /* not selectable */
    }
  }
  return true
}

function useFocusRequests(): void {
  const seq = useStore((s) => s.focusRequest?.seq)
  useEffect(() => {
    if (seq === undefined) return
    const req = useStore.getState().focusRequest
    if (!req) return
    useStore.getState().clearFocusRequest()
    let raf = 0
    let raf2 = 0

    const focusTarget = (): boolean => {
      const target = req.target
      if (target === 'title') {
        if (focusById('note-title-input', true)) return true
        if (focusById('template-title-input', true)) return true
        if (useStore.getState().view.type === 'templates') {
          // A built-in template is selected and has no editable title input; nothing to focus.
          return false
        }
        return false
      }
      if (target === 'search') {
        if (focusById('note-search-input', true)) return true
        if (focusById('template-search-input')) return true
        return false
      }
      // Editor
      const view = getActiveEditorView()
      if (view) {
        view.focus()
        return true
      }
      return false
    }

    if (req.target === 'search' && useStore.getState().distractionFree) {
      // Bring the note list back so the search field becomes visible.
      useStore.getState().toggleDistractionFree()
      raf = requestAnimationFrame(() => {
        focusTarget()
      })
      return () => cancelAnimationFrame(raf)
    }

    if (req.target === 'editor') {
      // Give the editor time to mount and register as the active view after a note/template switch.
      raf = requestAnimationFrame(() => {
        if (focusTarget()) return
        raf2 = requestAnimationFrame(() => {
          focusTarget()
        })
      })
      return () => {
        cancelAnimationFrame(raf)
        cancelAnimationFrame(raf2)
      }
    }

    const found = focusTarget()
    if (!found) {
      // The target pane may still be mounting (e.g. settings just closed). Retry on the next frame.
      raf = requestAnimationFrame(() => {
        if (!focusTarget()) {
          raf2 = requestAnimationFrame(() => {
            focusTarget()
          })
        }
      })
    }
    return () => {
      cancelAnimationFrame(raf)
      cancelAnimationFrame(raf2)
    }
  }, [seq])
}

export function App(): ReactNode {
  const loaded = useStore((s) => s.loaded)
  const view = useStore((s) => s.view)
  const settingsOpen = useStore((s) => s.settingsOpen)
  const distractionFree = useStore((s) => s.distractionFree)
  const sidebarVisible = useStore((s) => s.settings.sidebarVisible)
  const themeId = useStore((s) => s.settings.themeId)

  useThemeSync()
  useFocusRequests()

  // Native menu items send command ids to the renderer.
  useEffect(() => {
    return platform.onMenuCommand((id) => {
      if (!getCommand(id)) return
      runCommand(id)
    })
  }, [])

  // Platform flag for macOS-specific CSS (traffic-light spacing, drag regions).
  useEffect(() => {
    const root = document.documentElement
    root.dataset.platform = detectPlatform()
    root.dataset.electron = String(typeof window.api !== 'undefined')
  }, [])

  const appearance = getTheme(themeId).appearance
  const showSidebar = sidebarVisible && !distractionFree && !settingsOpen
  const isTemplates = view.type === 'templates' && !settingsOpen
  const showList = !distractionFree && !settingsOpen && !isTemplates

  return (
    <div
      className={[
        'app',
        `platform-${detectPlatform()}`,
        showSidebar ? 'has-sidebar' : 'no-sidebar',
        distractionFree ? 'is-distraction-free' : '',
        settingsOpen ? 'is-settings-open' : ''
      ]
        .filter(Boolean)
        .join(' ')}
      data-appearance={appearance}
      data-view={settingsOpen ? 'settings' : view.type}
    >
      {!loaded ? (
        <Splash />
      ) : (
        <>
          {showSidebar && <Sidebar />}

          <main className="workspace">
            {settingsOpen ? (
              <SettingsView />
            ) : isTemplates ? (
              <TemplatesView />
            ) : (
              <>
                {showList && <NoteList />}
                <EditorPane />
              </>
            )}
          </main>

          {!settingsOpen && !sidebarVisible && !distractionFree && (
            <button
              type="button"
              className="reveal-sidebar no-drag"
              title={`Show sidebar${shortcutLabel('nav:toggle-sidebar') ? ` (${shortcutLabel('nav:toggle-sidebar')})` : ''}`}
              aria-label="Show sidebar"
              onClick={() => useStore.getState().toggleSidebar()}
            >
              <PanelLeftOpen size={16} />
            </button>
          )}

          {distractionFree && (
            <button
              type="button"
              className="df-exit no-drag"
              title="Exit distraction-free mode (esc)"
              onClick={() => useStore.getState().toggleDistractionFree()}
            >
              <X size={14} />
              <span>Exit focus mode</span>
              <kbd className="kbd">esc</kbd>
            </button>
          )}

          <CommandPalette />
          <TemplatePicker />
          <Dialogs />
          <ContextMenu />
          <NoteLinkPicker />
          <Toasts />
          <DocumentTitle />
        </>
      )}
    </div>
  )
}

export default App
