import { useEffect, useMemo, useState, type ReactNode } from 'react'
import {
  Check,
  ChevronRight,
  Database,
  FileDown,
  FileInput,
  FileUp,
  FolderOpen,
  Info,
  Keyboard,
  Moon,
  Palette,
  PencilLine,
  RotateCcw,
  SlidersHorizontal,
  Sun,
  X
} from 'lucide-react'
import { useStore } from '../store/useStore'
import { EDITOR_FONTS, STATUS_LABELS, STATUS_ORDER, THEMES, getTheme, type Theme } from '../data/themes'
import { flattenNotebooks } from '../lib/notebooks'
import { BINDINGS, formatBinding, isMacPlatform, shortcutLabel } from '../lib/shortcuts'
import { getCommand } from '../lib/commands'
import { copyText, exportBackup, chooseImportBackup, importMarkdownFiles } from '../lib/actions'
import { platform } from '../lib/platform'
import { ThemeSwatch, Toggle, cx } from './ui'
import type { AppInfo, EditorMode, NoteStatus, SettingsTab } from '../types'

const TABS: { id: SettingsTab; label: string; icon: ReactNode }[] = [
  { id: 'general', label: 'General', icon: <SlidersHorizontal size={15} /> },
  { id: 'appearance', label: 'Appearance', icon: <Palette size={15} /> },
  { id: 'editing', label: 'Editing', icon: <PencilLine size={15} /> },
  { id: 'keymap', label: 'Keymap', icon: <Keyboard size={15} /> },
  { id: 'data', label: 'Data & Backup', icon: <Database size={15} /> },
  { id: 'about', label: 'About', icon: <Info size={15} /> }
]

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }): ReactNode {
  return (
    <div className="pref-row">
      <div className="pref-row-text">
        <div className="pref-row-label">{label}</div>
        {hint && <div className="pref-row-hint">{hint}</div>}
      </div>
      <div className="pref-row-control">{children}</div>
    </div>
  )
}

function Section({ title, description, children }: { title: string; description?: string; children: ReactNode }): ReactNode {
  return (
    <section className="pref-section">
      <div className="pref-section-head">
        <h2 className="pref-section-title">{title}</h2>
        {description && <p className="pref-section-desc">{description}</p>}
      </div>
      <div className="pref-card">{children}</div>
    </section>
  )
}

function GeneralTab(): ReactNode {
  const settings = useStore((s) => s.settings)
  const notebooks = useStore((s) => s.notebooks)
  const flat = useMemo(() => flattenNotebooks(notebooks), [notebooks])
  const templateCount = useStore((s) => s.notes.filter((n) => n.isTemplate && !n.deletedAt).length)

  return (
    <>
      <Section title="Notes" description="Defaults used when you create a new note.">
        <Row label="Default notebook" hint="New notes are filed here when no notebook is selected.">
          <select
            className="select-input"
            value={settings.lastBookId}
            onChange={(e) => useStore.getState().updateSettings({ lastBookId: e.target.value })}
            aria-label="Default notebook"
          >
            {flat.map(({ notebook, path }) => (
              <option key={notebook.id} value={notebook.id}>
                {path.map((p) => p.name).join(' / ')}
              </option>
            ))}
          </select>
        </Row>
        <Row label="Default status" hint="Applied to newly created notes.">
          <select
            className="select-input"
            value={settings.defaultStatus}
            onChange={(e) => useStore.getState().updateSettings({ defaultStatus: e.target.value as NoteStatus })}
            aria-label="Default status"
          >
            <option value="none">{STATUS_LABELS.none}</option>
            {STATUS_ORDER.map((status) => (
              <option key={status} value={status}>
                {STATUS_LABELS[status]}
              </option>
            ))}
          </select>
        </Row>
        <Row label="Sort notes by" hint="Pinned notes always stay on top of every list.">
          <select
            className="select-input"
            value={settings.sortOrder}
            onChange={(e) => useStore.getState().updateSettings({ sortOrder: e.target.value as 'updated' | 'created' | 'title' })}
            aria-label="Sort notes by"
          >
            <option value="updated">Last updated</option>
            <option value="created">Date created</option>
            <option value="title">Title (A → Z)</option>
          </select>
        </Row>
      </Section>

      <Section title="Templates" description="Reusable outlines for recurring notes.">
        <Row
          label="Note templates"
          hint={`${templateCount} custom template${templateCount === 1 ? '' : 's'} plus the built-in collection.`}
        >
          <div className="pref-btn-row">
            <button type="button" className="btn sm" onClick={() => useStore.getState().setView({ type: 'templates' })}>
              Open Templates
            </button>
            <button type="button" className="btn sm" onClick={() => useStore.getState().openTemplatePicker(null)}>
              New From Template…
            </button>
          </div>
        </Row>
      </Section>

      <Section title="Interface">
        <Toggle
          label="Show sidebar"
          hint="Hide the navigation sidebar for more room. Bring it back with the shortcut or from this panel."
          checked={settings.sidebarVisible}
          onChange={(v) => useStore.getState().updateSettings({ sidebarVisible: v })}
        />
      </Section>
    </>
  )
}

function AppearanceTab(): ReactNode {
  const settings = useStore((s) => s.settings)
  const current = getTheme(settings.themeId)
  const dark = THEMES.filter((t) => t.appearance === 'dark')
  const light = THEMES.filter((t) => t.appearance === 'light')

  const ThemeCard = ({ theme }: { theme: Theme }): ReactNode => {
    const active = settings.themeId === theme.id
    return (
      <button
        type="button"
        className={cx('theme-card', active && 'is-active')}
        aria-pressed={active}
        onClick={() => useStore.getState().setTheme(theme.id)}
      >
        <ThemeSwatch theme={theme} className="theme-card-swatch" />
        <span className="theme-card-meta">
          <span className="theme-card-name">{theme.name}</span>
          <span className="theme-card-sub">
            {theme.appearance === 'dark' ? 'Dark' : 'Light'}
            {theme.id === settings.lastThemeByAppearance[theme.appearance] && theme.appearance !== current.appearance
              ? ' · remembered'
              : ''}
          </span>
        </span>
        {active && (
          <span className="theme-card-check">
            <Check size={13} />
          </span>
        )}
      </button>
    )
  }

  const onFontSize = (n: number): void => {
    if (Number.isFinite(n)) useStore.getState().updateSettings({ editorFontSize: Math.min(22, Math.max(11, n)) })
  }
  const onLineHeight = (n: number): void => {
    if (Number.isFinite(n)) useStore.getState().updateSettings({ editorLineHeight: Math.min(2.2, Math.max(1.3, n)) })
  }

  return (
    <>
      <Section
        title="Theme"
        description="Every color in the app comes from the active theme. Toggle light and dark quickly with the shortcut below."
      >
        <div className="theme-toggle-row">
          <div className="theme-current">
            <ThemeSwatch theme={current} className="theme-swatch-lg" />
            <div>
              <div className="pref-row-label">{current.name}</div>
              <div className="pref-row-hint">{current.appearance === 'dark' ? 'Dark theme' : 'Light theme'}</div>
            </div>
          </div>
          <button type="button" className="btn sm" onClick={() => useStore.getState().toggleAppearance()}>
            {current.appearance === 'dark' ? <Sun size={14} /> : <Moon size={14} />}
            Switch to {current.appearance === 'dark' ? 'light' : 'dark'}
            {shortcutLabel('view:toggle-appearance') && <kbd className="kbd">{shortcutLabel('view:toggle-appearance')}</kbd>}
          </button>
        </div>

        <div className="theme-group-label">
          <Moon size={12} /> Dark themes
        </div>
        <div className="theme-grid">
          {dark.map((t) => (
            <ThemeCard key={t.id} theme={t} />
          ))}
        </div>

        <div className="theme-group-label">
          <Sun size={12} /> Light themes
        </div>
        <div className="theme-grid">
          {light.map((t) => (
            <ThemeCard key={t.id} theme={t} />
          ))}
        </div>
      </Section>

      <Section title="Typography" description="Editor typography is previewed live in the box below.">
        <div
          className="font-sample"
          style={{
            fontFamily: EDITOR_FONTS[settings.editorFont],
            fontSize: `${settings.editorFontSize}px`,
            lineHeight: settings.editorLineHeight
          }}
        >
          <div className="font-sample-h"># The quick brown fox</div>
          <div>
            Jumps over the lazy dog — <strong>bold</strong>, <em>italic</em> and <code>`inline code`</code>.
          </div>
        </div>
        <Row label="Editor font">
          <select
            className="select-input"
            value={settings.editorFont}
            onChange={(e) => useStore.getState().updateSettings({ editorFont: e.target.value as 'mono' | 'sans' | 'serif' })}
            aria-label="Editor font"
          >
            <option value="mono">Monospace</option>
            <option value="sans">Sans-serif</option>
            <option value="serif">Serif</option>
          </select>
        </Row>
        <Row label="Font size" hint={`${settings.editorFontSize}px`}>
          <div className="slider-row">
            <input
              type="range"
              min={11}
              max={22}
              step={1}
              value={settings.editorFontSize}
              onChange={(e) => onFontSize(Number(e.target.value))}
              aria-label="Editor font size"
            />
            <span className="slider-value">{settings.editorFontSize}px</span>
          </div>
        </Row>
        <Row label="Line height" hint={settings.editorLineHeight.toFixed(1)}>
          <div className="slider-row">
            <input
              type="range"
              min={1.3}
              max={2.2}
              step={0.1}
              value={settings.editorLineHeight}
              onChange={(e) => onLineHeight(Number(e.target.value))}
              aria-label="Editor line height"
            />
            <span className="slider-value">{settings.editorLineHeight.toFixed(1)}</span>
          </div>
        </Row>
      </Section>
    </>
  )
}

function EditingTab(): ReactNode {
  const settings = useStore((s) => s.settings)
  const modes: { id: EditorMode; label: string; hint: string }[] = [
    { id: 'edit', label: 'Editor', hint: 'Markdown only' },
    { id: 'split', label: 'Side-by-side', hint: 'Editor + preview' },
    { id: 'preview', label: 'Preview', hint: 'Rendered only' }
  ]

  return (
    <>
      <Section title="Default view" description="How the editor pane opens. You can switch at any time from the editor header.">
        <div className="mode-cards">
          {modes.map((m) => (
            <button
              key={m.id}
              type="button"
              className={cx('mode-card', settings.editorMode === m.id && 'is-active')}
              aria-pressed={settings.editorMode === m.id}
              onClick={() => useStore.getState().setEditorMode(m.id)}
            >
              <span className="mode-card-label">{m.label}</span>
              <span className="mode-card-hint">{m.hint}</span>
            </button>
          ))}
        </div>
      </Section>

      <Section title="Editor">
        <Toggle
          label="Show line numbers"
          hint="Display the line-number gutter beside the editor."
          checked={settings.showLineNumbers}
          onChange={(v) => useStore.getState().updateSettings({ showLineNumbers: v })}
        />
        <Toggle
          label="Wrap long lines"
          hint="Soft-wrap paragraphs at the width of the pane instead of scrolling sideways."
          checked={settings.lineWrapping}
          onChange={(v) => useStore.getState().updateSettings({ lineWrapping: v })}
        />
        <Toggle
          label="Spell check"
          hint="Underline misspelled words using the system dictionary. Right-click a word for suggestions."
          checked={settings.spellcheck}
          onChange={(v) => useStore.getState().updateSettings({ spellcheck: v })}
        />
      </Section>

      <Section title="Formatting toolbar">
        <Toggle
          label="Show formatting toolbar"
          hint="Buttons for bold, headings, lists, quotes, code and links above the editor."
          checked={settings.showToolbar}
          onChange={(v) => useStore.getState().updateSettings({ showToolbar: v })}
        />
      </Section>
    </>
  )
}

function KeymapTab(): ReactNode {
  const isMac = isMacPlatform()
  const categories = useMemo(() => {
    const order: string[] = []
    const map = new Map<string, typeof BINDINGS>()
    for (const b of BINDINGS) {
      if (b.platform === 'mac' && !isMac) continue
      if (b.platform === 'other' && isMac) continue
      const cat = getCommand(b.id)?.category ?? 'Other'
      if (!map.has(cat)) {
        map.set(cat, [])
        order.push(cat)
      }
      map.get(cat)!.push(b)
    }
    return order.map((cat) => ({ category: cat, bindings: map.get(cat)! }))
  }, [isMac])

  const whereLabel = (w: string): string => (w === 'always' ? 'Anywhere' : w === 'editor' ? 'Editor focus' : 'Note list / app')

  return (
    <>
      <Section
        title="Keyboard shortcuts"
        description={`Active on ${isMac ? 'macOS' : 'Windows / Linux'}. Formatting shortcuts only fire while the editor is focused; note actions like Pin and Trash only fire outside text fields so they never interfere with typing.`}
      >
        <div className="keymap-summary">
          <span>
            <strong>{BINDINGS.filter((b) => !b.platform || b.platform === (isMac ? 'mac' : 'other')).length}</strong> shortcuts
          </span>
          <span className="keymap-summary-hint">
            Press <kbd className="kbd">{shortcutLabel('nav:palette') ?? '⌘K'}</kbd> to run any command by name.
          </span>
        </div>
      </Section>

      {categories.map(({ category, bindings }) => (
        <section className="pref-section" key={category}>
          <div className="pref-section-head">
            <h2 className="pref-section-title">{category}</h2>
          </div>
          <div className="pref-card keymap-card">
            {bindings.map((b, i) => (
              <div className="keymap-row" key={`${b.id}:${b.code}:${i}`}>
                <span className="keymap-action">{getCommand(b.id)?.title ?? b.id}</span>
                <span className="keymap-where">{whereLabel(b.where)}</span>
                <kbd className="kbd keymap-keys">{formatBinding(b, isMac)}</kbd>
              </div>
            ))}
          </div>
        </section>
      ))}

      <section className="pref-section">
        <div className="pref-card keymap-extra">
          <div className="keymap-extra-title">Also worth knowing</div>
          <ul>
            <li>
              <kbd className="kbd">↑</kbd> <kbd className="kbd">↓</kbd> move through the note list when no text field is focused.
            </li>
            <li>
              <kbd className="kbd">Shift</kbd> + click selects a range of notes; <kbd className="kbd">{isMac ? '⌘' : 'Ctrl'}</kbd> + click
              toggles individual notes.
            </li>
            <li>
              Type <code>[[</code> in the editor to link another note, and <kbd className="kbd">Esc</kbd> closes menus, pickers and
              dialogs.
            </li>
            <li>CodeMirror adds its own editing keys inside the editor, such as {isMac ? '⌘F' : 'Ctrl+F'} to find and replace text.</li>
          </ul>
        </div>
      </section>
    </>
  )
}

function DataTab(): ReactNode {
  const notes = useStore((s) => s.notes)
  const notebooks = useStore((s) => s.notebooks)
  const tags = useStore((s) => s.tags)
  const lastSavedAt = useStore((s) => s.lastSavedAt)
  const [dataPath, setDataPath] = useState('')

  useEffect(() => {
    let alive = true
    void platform.getDataPath().then((p) => {
      if (alive) setDataPath(p)
    })
    return () => {
      alive = false
    }
  }, [])

  const live = notes.filter((n) => !n.deletedAt && !n.isTemplate).length
  const templates = notes.filter((n) => n.isTemplate && !n.deletedAt).length
  const trashed = notes.filter((n) => n.deletedAt !== null && !n.isTemplate).length

  return (
    <>
      <Section title="Storage" description="Inkwell stores everything in one human-readable JSON file on this computer. Nothing leaves your machine.">
        <Row label="Data folder" hint="data.json lives here, alongside an automatic data.backup.json snapshot.">
          <div className="path-box">
            <code className="path-text" title={dataPath}>
              {dataPath || '…'}
            </code>
            <button
              type="button"
              className="icon-btn sm"
              title="Copy folder path"
              onClick={() => {
                void copyText(dataPath).then((ok) => {
                  useStore.getState().pushToast(ok ? 'Data folder path copied' : 'Could not copy the path', {
                    kind: ok ? 'info' : 'error'
                  })
                })
              }}
            >
              <FileDown size={14} />
            </button>
          </div>
        </Row>
        <Row label="Open in file manager">
          <button type="button" className="btn sm" onClick={() => void platform.openDataFolder()}>
            <FolderOpen size={14} /> Open Data Folder
          </button>
        </Row>
        <Row label="Last saved">
          <span className="pref-static">
            {lastSavedAt ? new Date(lastSavedAt).toLocaleTimeString() : 'Not saved yet'} · changes autosave after a short pause
          </span>
        </Row>
      </Section>

      <Section title="Backup & restore" description="Export a full snapshot of notebooks, tags, notes, templates and preferences, or import Markdown files as new notes.">
        <div className="pref-stats">
          <div className="pref-stat">
            <div className="pref-stat-value">{live}</div>
            <div className="pref-stat-label">Notes</div>
          </div>
          <div className="pref-stat">
            <div className="pref-stat-value">{templates}</div>
            <div className="pref-stat-label">Templates</div>
          </div>
          <div className="pref-stat">
            <div className="pref-stat-value">{notebooks.length}</div>
            <div className="pref-stat-label">Notebooks</div>
          </div>
          <div className="pref-stat">
            <div className="pref-stat-value">{tags.length}</div>
            <div className="pref-stat-label">Tags</div>
          </div>
          <div className="pref-stat">
            <div className="pref-stat-value">{trashed}</div>
            <div className="pref-stat-label">In Trash</div>
          </div>
        </div>
        <div className="pref-btn-grid">
          <button type="button" className="btn" onClick={() => void exportBackup()}>
            <FileDown size={15} />
            <span>
              <strong>Export Backup…</strong>
              <small>Save a complete JSON snapshot</small>
            </span>
          </button>
          <button type="button" className="btn" onClick={() => void chooseImportBackup()}>
            <FileUp size={15} />
            <span>
              <strong>Import Backup…</strong>
              <small>Replace this workspace from a file</small>
            </span>
          </button>
          <button type="button" className="btn" onClick={() => void importMarkdownFiles()}>
            <FileInput size={15} />
            <span>
              <strong>Import Markdown Files…</strong>
              <small>Add .md files into an “Imported” notebook</small>
            </span>
          </button>
        </div>
      </Section>

      <Section title="Reset" description="Start over with the original demo workspace.">
        <Row label="Reset to demo content" hint="Removes all notebooks, tags, notes and templates on this computer and restores the sample workspace.">
          <button
            type="button"
            className="btn sm danger-outline"
            onClick={() => useStore.getState().openDialog({ kind: 'confirm-reset-demo' })}
          >
            <RotateCcw size={14} /> Reset Workspace…
          </button>
        </Row>
      </Section>
    </>
  )
}

function AboutTab(): ReactNode {
  const [info, setInfo] = useState<AppInfo | null>(null)
  useEffect(() => {
    let alive = true
    void platform.appInfo().then((i) => {
      if (alive) setInfo(i)
    })
    return () => {
      alive = false
    }
  }, [])

  const rows: [string, string][] = info
    ? [
        ['Version', info.version],
        ['Electron', info.electron],
        ['Chromium', info.chrome],
        ['Node.js', info.node],
        ['Platform', info.platform],
        ['Data folder', info.dataDir],
        ['Build', info.packaged ? 'Packaged application' : 'Development / unpackaged']
      ]
    : []

  return (
    <>
      <section className="pref-section">
        <div className="pref-card about-hero">
          <div className="about-mark" aria-hidden="true">
            <svg width="40" height="40" viewBox="0 0 48 48" fill="none">
              <rect x="6" y="6" width="36" height="36" rx="10" fill="var(--accent)" />
              <path d="M16 31.5c3.5 0 5-2 5-6.5V15h3v13.5c0 4-2.5 6.5-7 6.5h-1v-3.5z" fill="var(--accent-contrast)" />
              <circle cx="30.5" cy="20" r="2.6" fill="var(--accent-contrast)" />
              <path d="M27.5 29.5c2.6 1.3 5.4 1 7.5-.8" stroke="var(--accent-contrast)" strokeWidth="2.6" strokeLinecap="round" />
            </svg>
          </div>
          <div>
            <div className="about-name">Inkwell</div>
            <div className="about-tagline">A personal, offline-first Markdown notebook for the desktop.</div>
          </div>
        </div>
      </section>

      <Section title="Details">
        <div className="about-table">
          {rows.map(([k, v]) => (
            <div className="about-row" key={k}>
              <span className="about-key">{k}</span>
              <span className="about-val" title={v}>
                {v}
              </span>
            </div>
          ))}
          {!info && <div className="about-row">Loading application details…</div>}
        </div>
      </Section>

      <Section title="About this project">
        <div className="about-text">
          <p>
            Inkwell is a clean-room, original desktop app built for personal use. Its three-pane layout, Telescope command palette and
            keyboard-first workflow are inspired by{' '}
            <button
              type="button"
              className="link-btn"
              onClick={() => {
                void platform.openExternal('https://www.inkdrop.app/')
              }}
            >
              Inkdrop
            </button>
            , but it shares no code, artwork, branding or content with it and is not affiliated with or endorsed by Inkdrop.
          </p>
          <p>
            All notes, templates and themes bundled with the app are original. Your workspace belongs to you: every note is stored as plain
            data on disk and can be exported at any time.
          </p>
          <p className="about-stack">
            Built with Electron, React, CodeMirror 6, markdown-it, KaTeX, Mermaid, highlight.js, zustand and lucide icons.
          </p>
        </div>
      </Section>
    </>
  )
}

export function SettingsView(): ReactNode {
  const tab = useStore((s) => s.settingsTab)
  const close = (): void => useStore.getState().closeSettings()

  return (
    <div className="settings-view" role="region" aria-label="Preferences">
      <aside className="settings-sidebar">
        <div className="settings-sidebar-drag drag-region" />
        <div className="settings-title">Preferences</div>
        <nav className="settings-tabs" aria-label="Preference sections">
          {TABS.map((t) => (
            <button
              key={t.id}
              type="button"
              className={cx('settings-tab', tab === t.id && 'is-active')}
              aria-current={tab === t.id ? 'page' : undefined}
              onClick={() => useStore.getState().setSettingsTab(t.id)}
            >
              <span className="settings-tab-icon">{t.icon}</span>
              <span>{t.label}</span>
              <ChevronRight size={13} className="settings-tab-arrow" />
            </button>
          ))}
        </nav>
        <div className="settings-sidebar-foot">
          <span>
            <kbd className="kbd">esc</kbd> closes preferences
          </span>
        </div>
      </aside>

      <div className="settings-main">
        <header className="settings-header drag-region">
          <div className="settings-header-title">{TABS.find((t) => t.id === tab)?.label ?? 'Preferences'}</div>
          <button type="button" className="icon-btn no-drag" title="Close preferences (esc)" onClick={close}>
            <X size={18} />
          </button>
        </header>
        <div className="settings-scroll">
          <div className="settings-content">
            {tab === 'general' && <GeneralTab />}
            {tab === 'appearance' && <AppearanceTab />}
            {tab === 'editing' && <EditingTab />}
            {tab === 'keymap' && <KeymapTab />}
            {tab === 'data' && <DataTab />}
            {tab === 'about' && <AboutTab />}
          </div>
        </div>
      </div>
    </div>
  )
}
