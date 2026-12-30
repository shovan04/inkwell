# Inkwell — reverse-engineering plan & implementation notes

Inkwell is a clean-room, original desktop app for writing Markdown in a three-pane notebook
layout, inspired by the shape and workflow of [Inkdrop](https://www.inkdrop.app/). It shares no
code, artwork, branding or content with Inkdrop. This document records how the reference
application was studied, what was implemented, how the code is organised, and what comes next.

- App: **Inkwell** (Electron 45 + React 19 + TypeScript + zustand + CodeMirror 6)
- License for this code: MIT (see the repository `LICENSE` if present; otherwise MIT applies to
  the clean-room implementation written for this project)
- Status: working application + automated end-to-end coverage (see [Testing](#testing))

---

## 1. How the reference was studied

The study used Inkdrop's public documentation and screenshots (kept during development under
`/tmp/inkdrop_docs/`), plus hands-on exploration of the reference UI. The documentation covered,
among others:

- `reference_fuzzy-finder-telescope.md` — the Telescope command palette: sources, prefix scoping
  (`>` commands, `b` notebooks, `t` tags, `#` headings, `h` themes), modifier keys
  (⌘/⌥/⇧ variants) and keybinding hints.
- `reference_search-and-filter-notes.md` — search syntax: `book:`, `tag:`, `status:`, `title:`,
  `body:`, quoted phrases, `-` exclusions, and the rule that a query made only of exclusions
  matches nothing.
- `reference_organize-notebooks.md` — notebooks, nested notebooks, workspaces, tags, statuses,
  pinning, trash/restore/permanent delete, and the Trash view behaviour.
- Additional reference notes/screenshots for the editor (modes, distraction-free), templates,
  preferences, and the command palette.

Observations that drove the design:

1. **Three-pane, keyboard-first layout.** Notebooks/tags/statuses in the left pane, a searchable
   note list in the middle, and the editor on the right. The note list doubles as the place for
   bulk actions and, in Trash, for read-only review.
2. **Telescope is the universal launcher.** A single palette with scoped sources (a prefix plus a
   space) and different Enter/⌘↵/⇧↵ actions per item type. Typing the prefix without a space is
   an ordinary query.
3. **Search is qualifier-based.** Inline filter chips, scope-aware search (view vs. all notebooks),
   and quoted phrase/exclusion support.
4. **Templates are first-class.** Built-in templates plus user templates; applying to the open
   note merges tags/status/date tokens, while creating a new note uses the template's `newTitle`.
5. **Trash is a real view.** Read-only notes, restore, restore-to-notebook, permanent delete and
   empty trash, with undo toasts for destructive moves.
6. **Preferences are structured tabs** (General, Appearance, Editing, Keymap, Data & Backup,
   About) with theme cards, keybinding lists, data paths/stats and backup actions.

The implementation intentionally mirrors the *workflow* and information architecture, not the
original's visual assets or code. Colours, type, icons and copy are original.

---

## 2. Feature matrix

| Area | Reference capability | Inkwell implementation | Status |
| --- | --- | --- | --- |
| Workspace | Three-pane note list + editor | Sidebar / note list / editor, resizable by CSS grid | ✅ |
| Notebooks | Flat + nested notebooks, icons, counts, collapse | Nested tree, per-notebook icons, counts, collapse state, workspace (⌘-open / double-click) | ✅ |
| Tags | Tags with colours, tag sidebar, context actions | Coloured tags, chips with remove, add-tag popover with colour picker, tag context menu | ✅ |
| Statuses | Statuses (none/active/on hold/completed/dropped) with dots | Status menu, counts, status filters, per-note status in the meta row | ✅ |
| Pinning | Pin/unpin, pinned view | Pin/unpin (shortcut + context menu), Pinned view, pin icon in cards | ✅ |
| Notes | Create, rename, duplicate, delete, restore, permanent delete | Full lifecycle via list context menus, keyboard shortcuts, Trash view, undo toasts | ✅ |
| Trash | Trash view, restore, empty trash, permanent delete | Trash view with read-only editor, banner actions, confirm dialogs, Empty Trash, undo toast | ✅ |
| Search | Qualifiers, phrases, exclusions, scope | `book:`/`tag:`/`status:`/`title:`/`body:`, quotes, `-`, relevance ordering, qualifier chips, scope chip, global search | ✅ |
| `book:` matching | Notebook or subtree | Matches notebook by id/name/path **and its descendants** (aligned with notebook view) | ✅ |
| Telescope | Command palette with sources/actions | 5 sources, prefix+space scoping, per-kind Enter/⌘↵/⇧↵, fuzzy match, highlights, recent usage, theme/note/notebook/tag actions | ✅ |
| Templates | Built-in + custom templates, apply/create/fork | 19 built-in templates in 6 categories, custom templates (notes with `isTemplate`), apply to note / create new / fork / customize, recent templates, `{{date}}` tokens | ✅ |
| Editor | Markdown editing, modes, formatting | CodeMirror 6 markdown, edit/split/preview, format toolbar, shortcuts, line numbers/wrapping/spellcheck/font/size | ✅ |
| Preview | Live Markdown rendering | markdown-it + KaTeX + highlight.js + Mermaid + task lists + tables + note links + headings/IDs + copy-code buttons | ✅ |
| Task lists | Checkboxes in preview/source | Clickable checkboxes that edit the source, fenced-code aware | ✅ |
| Note links | `[[...]]` and Markdown links | Note-link picker on `[[`, `inkwell://note/…` links, back/forward history, anchor jumps | ✅ |
| History | Back/forward navigation | History stack per selection, ⌘←/⌘→, note-link navigation | ✅ |
| Themes | Multiple themes, dark/light | 8 themes (4 dark, 4 light) as CSS variables, per-appearance memory, theme switcher in palette/settings, live CSS `color-mix` styling | ✅ |
| Formatting | Markdown formatting shortcuts | Inline/block formats (bold, italic, strike, code, code block, link, list, quote, task) via editor commands | ✅ |
| Preferences | Tabs, theme cards, keymap, data/about | General/Appearance/Editing/Keymap/Data & Backup/About, live controls, 37 keybinding rows, data stats/path, version info | ✅ |
| Import/export | Markdown, HTML, JSON backup | Export note as Markdown/HTML, export/import JSON backup, import Markdown files (frontmatter/H1 title rules), reset to demo | ✅ |
| Persistence | Local store | Single `data.json` in `app.getPath('userData')` (or `INKWELL_USER_DATA`), atomic tmp+rename, first-save backup, autosave with save status | ✅ |
| Shortcuts | Extensive keymap | 39 bindings, renderer-first (menu displays accelerators only), context-aware (`editor` vs `notEditable`), keymap settings view | ✅ |
| Desktop | Native window/menu | Electron window, hidden inset traffic lights, custom menu with command forwarding, single-instance, reload/close handling | ✅ |
| Packaging | Desktop distribution | electron-builder DMG/zip (macOS) and zip (Linux), app icon, ASAR, installer-ready config | ✅ (unsigned by default) |

---

## 3. Architecture

### 3.1 Process model

```
Main process (Node/Electron)
  ├─ window management, native menu (command ids → renderer via menu:command)
  ├─ single-instance lock, protocols/custom schemes not required
  ├─ persistence: atomic reads/writes of data.json + data.backup.json
  ├─ dialogs for export/import (file:export, backup:export/import, file:pick-markdown)
  └─ preload bridge (contextIsolation, nodeIntegration off)

Preload (contextBridge)
  └─ platform/appInfo/save/backup/import/dialog APIs → ipcRenderer.invoke

Renderer (React 19 + Vite)
  ├─ App shell: sidebar, note list, editor, overlays (palette/pickers/settings/dialogs/menus/toasts)
  ├─ store (zustand): notes, notebooks, tags, settings, view, selection, history, UI state
  ├─ components: Sidebar, NoteList, EditorPane, MarkdownPreview, CommandPalette,
  │     TemplatePicker, NoteLinkPicker, TemplatesView, SettingsView, Dialogs, ContextMenu, Toasts
  └─ lib: search, templates, markdown (markdown-it + plugins), notebooks, toc, fuzzy,
        shortcuts/keybindings, export, persistence normalization, editor bridge (CodeMirror)
```

Build: `electron-vite` (main + preload + renderer), Vite for the renderer, TypeScript in
two tsconfigs (node/web). `npm run build` emits `out/main`, `out/preload`, `out/renderer`.
The renderer is code-split (Mermaid, highlight.js languages, etc.).

### 3.2 State & persistence

- One zustand store holds the whole workspace plus transient UI state (view, selection, history,
  palette/dialog/menu/picker state, toasts, save state).
- Mutations are normalized through helpers (`updateNote`, `trashNotes`, `restoreNotes`,
  `deleteNotesForever`, `emptyTrash`, tag/notebook actions, template actions).
- Persisted shape (single JSON file):

```json
{
  "version": 1,
  "savedAt": "2026-12-30T…",
  "data": {
    "notebooks": [{ "id", "name", "parentId", "icon", "createdAt" }],
    "tags": [{ "id", "name", "color" }],
    "notes": [{
      "id", "title", "body", "bookId", "tags": [tagId…],
      "status": "none|active|onHold|completed|dropped",
      "pinned", "createdAt", "updatedAt", "deletedAt",
      "trashedFromBookId?", "isTemplate?"
    }],
    "settings": {
      "themeId", "lastThemeByAppearance", "editorMode", "editorFont", "editorFontSize",
      "editorLineHeight", "showLineNumbers", "lineWrapping", "showToolbar", "spellcheck",
      "defaultStatus", "recentTemplates", "lastBookId", "lastNoteId", "collapsedBooks",
      "sortOrder", "sidebarVisible"
    }
  }
}
```

- Writes are atomic (write `data.json.tmp`, then rename). On the first save of a session the
  previous `data.json` is copied to `data.backup.json`.
- `INKWELL_USER_DATA` overrides the userData directory (used by the test harness).
- `normalisePersisted` validates/fills defaults and tolerates missing fields, so older/partial
  data and backups still load.
- UI-only state (palette, menus, dialogs, selection, search, history) is never persisted.

### 3.3 Editor & rendering

- CodeMirror 6 markdown editor with a extented keymap/commands for formatting, link insertion,
  list/quote/task handling, and a bridge (`editorBridge`) that exposes the active CM view for
  line reveals and range inserts (note-link picker, TOC jump, template application).
- Preview: markdown-it with KaTeX, task lists, a heading-id rule, note-link href rewriting and
  external-link handling; highlight.js for code, Mermaid for diagrams (async, with error fallback),
  and custom CSS for tasks/tables/code blocks. Checkboxes are interactive in live previews and
  edit the source by flipping the marker (skipping fenced code blocks).
- Modes: edit, split (editor + preview), preview; distraction-free hides the sidebar/list and
  cleans the header/status chrome.

### 3.4 Search

- Parser tokenizes qualifiers (`book:`, `tag:`, `status:`, `title:`, `body:`), quoted phrases,
  `-` negations, and free terms. A query consisting only of exclusions matches nothing (matches
  the reference rule: a query needs a positive condition).
- Matching is case-insensitive substring/inclusion based; `book:` resolves a notebook by id/name/
  path and includes its subtree; `status:` normalizes status words; `tag:` resolves tag ids/names.
- Results are filtered through `matchesQuery` and ordered by `scoreNote`; the list highlights
  matching terms (`search-hit`) and shows qualifier chips and a scope chip.
- Scope chip: in a notebook/status/tag view the filter starts view-scoped; clicking it switches
  to all notes (and back). All Notes searches everything.

### 3.5 Templates

- Built-in templates are data (`BUILTIN_TEMPLATES`, 19 entries, 6 categories) with tags, status,
  optional `newTitle` (`{{date}}`, `{{time}}`, `{{datetime}}` tokens) and a Markdown body.
- Custom templates are ordinary notes flagged `isTemplate`; they appear in a “Custom” group and
  can be edited, renamed, duplicated, deleted, pinned, and used as templates.
- Applying to a note: replaces the body, merges tags (creating missing ones), sets the status only
  when the note has none, keeps the title if non-empty (otherwise uses `newTitle`), and records
  the template in `recentTemplates`. Creating from a template makes a new note (in the current
  notebook/last notebook) and applies the same rules.
- Forking/customizing a built-in creates a custom copy from the built-in body/tags/status.

### 3.6 Menus, dialogs, overlays

- Native menu items forward command ids (`menu:command`) so the renderer stays the single source
  of truth for behaviour and keybinding registration (`registerAccelerator: false`).
- Overlays: Telescope palette, template picker, note-link picker, context menus, modal dialogs
  (notebook/tag CRUD, trash confirmations, backup restore, reset demo), settings view, toasts.
- Z-index layers: modal 900, palette 950, link picker 960, context menu 1000, toasts 1100.
- Drag regions and `.no-drag` marks handle the inset title bar; macOS selectors are scoped with
  `.platform-darwin` where traffic-light/space matters.

---

## 4. UI specification (what the user sees)

- **Window**: 1360×880 initial (min 1000×640), hidden-inset title bar with traffic lights,
  background colour matched to the theme, custom menu bar (command forwarding).
- **Sidebar**: All Notes / Pinned / Templates counts; Notebooks heading with search + new buttons
  and a workspace banner when a workspace is active; a nested notebook tree (indent 14px per depth,
  icons, counts, context actions); Status section (four statuses with counts); Tags section
  (colour dots, counts, new tag); footer with save status (click to save now).
- **Note list**: title + new-note button; filter search with clear button and qualifier suggestions;
  scope chip outside the search in non-All views; qualifier chips; bulk bar (multi-select actions);
  trash toolbar (restore/delete/empty); cards with title, excerpt/meta (status dot, notebook, tags,
  pin), selected/hover states, multi-select (shift-click / select all); footer with counts and hints.
- **Editor**: trash banner (restore/restore to/delete forever) when trashed; title field; mode
  segmented control (Edit / Split / Preview); meta row (notebook menu, status menu, tag editor,
  read-only note); format toolbar; CodeMirror area; status bar (mode, line/column, words, chars);
  distraction-free class when active.
- **Preview**: rendered Markdown with copy-code buttons, links (note links open/anchor jumps),
  Mermaid diagrams, KaTeX, highlighted code, task checkboxes, tables, heading anchors.
- **Telescope**: source list on empty input, scoped results otherwise, per-kind icons/shortcuts,
  fuzzy highlights, grouped sections for mixed queries, footer hints, Esc-clears-then-closes,
  ⌫-back from a scope, ⇧/⌘ variants per item kind.
- **Template picker**: search, grouped templates, live preview, warning when applying over a
  non-empty note, Apply to This Note / Create New Note (⌘↵), Esc cancels.
- **Templates workspace**: template list (built-in/custom groups), editor/preview for the selected
  template (editable only for custom), actions (Use Template, Customize/Duplicate/Delete),
  counts and badges.
- **Preferences**: sidebar tabs + main pane per tab; theme cards; editor controls; keymap table;
  data stats/buttons/path; about/version and a clear clean-room statement.
- **Dialogs/menus/toasts**: consistent cards, destructive styling, confirm-before-delete,
  toasts with optional actions (Undo/Show in Folder), keyboard Esc to close.

---

## 5. Packaging & distribution

- `electron-builder.yml` configures appId `com.shovan.inkwell`, product name Inkwell, mac
  (DMG + zip, arm64/x64, category productivity, hardened runtime, icon), Linux zip, and the DMG
  layout (drag to Applications).
- `npm run package` → unsigned macOS `dist/` unpackaged app (`--dir`); `npm run dist` → macOS
  DMG/zip artifacts (arm64/x64, ad-hoc signed when no identity is configured; notarization
  disabled in the config — add `mac.notarize`/credentials for distribution).
- The app icon lives in `resources/icon.png` + `resources/icon.icns` (original generated mark).
- ASAR packaging includes `out/**` and `package.json`; renderer bundles dependencies, so the
  packaged app does not ship the dev toolchain.
- Dev runs may show an Electron security warning about `unsafe-eval` because Mermaid/eval-style
  features need it in unpackaged/dev builds; packaged builds use the app's CSP and do not.
- Code signing/notarization: not configured with credentials. For distribution on macOS, set up
  Apple Developer signing/notarization (or distribute an unsigned build with the usual warning).

### Dependency & security notes

`npm audit` reports 0 vulnerabilities. The build toolchain uses npm overrides to keep transitive
dev dependencies patched: `katex` 0.19.5 (also forced for the markdown-it-Katex plugin, replacing
the old nested copy), `tar` 8.2.3, and patched `minimatch` 11.0.31 / `semver` 7.8.6 for
`app-builder-lib` and `@electron/universal`. `electron-builder` is on the latest 26.x (26.18.1),
which pulls `@electron/rebuild` 4.2.1 / `node-gyp` 12.4.0. These overrides only affect the
development/build toolchain; the app runtime bundles its own dependencies.

---

## 6. Testing

Automated coverage uses Playwright's `_electron` launcher with a throwaway `INKWELL_USER_DATA`
directory, so runs are isolated and repeatable. Two suites were used:

- **Main flows** (structure, note links + history, Telescope sources/scoping/actions, template
  picker create/apply, themes, notebook/tag views, TOC jump, search qualifiers + scope chip,
  note creation with full Markdown preview (KaTeX/Mermaid/hljs/tasks/tables), task toggle, split
  mode, tag popover with colours, status/notebook menus, notebook/tag CRUD, trash/restore/delete
  forever/empty trash, sidebar toggle, distraction-free, templates workspace customize/duplicate/
  delete, settings tabs, data.json shape and UI-state exclusion).
- **Backup/import/export flows** (note-link picker, apply template to an existing note, backup
  export → trash → restore, Markdown import with frontmatter/H1 rules, note Markdown/HTML export,
  pin/unpin, relaunch persistence).

Both suites report pass/fail per step plus page/console errors. Run after `npm run build`:

```bash
npm run test:e2e
# or individually:
node tests/e2e-notes.mjs
node tests/e2e-backup-restore.mjs
```

The harness scripts live in `tests/` and are self-contained: they launch `electron .` with
`INKWELL_USER_DATA` pointed at a temporary directory (override with `E2E_BASE`) and write
screenshots under a temp folder.

### Known test-only notes

- The palette requires prefix + Space to scope (`> `, `b `, `t `, `# `, `h `); typing `>` alone is
  a normal query (by design).
- Template picker is opened from the palette command (or note context menu/editor action), not by
  typing an unscoped query.
- Empty Trash is only reachable when Trash is non-empty.

---

## 7. Roadmap / phases

### Shipped (this implementation)

1. Core three-pane app, notebooks (nested), tags, statuses, pinning, trash lifecycle.
2. Search with qualifiers, phrases, exclusions, scope, highlighting.
3. Telescope with 5 sources and context actions; note links + history; TOC jumps.
4. Markdown preview pipeline (KaTeX, highlight.js, Mermaid, tasks, tables, copy buttons).
5. Templates (built-in/custom) with apply/create/fork and recent usage.
6. 8 themes, preferences (including keymap/data/about), keyboard shortcuts.
7. Import/export (note Markdown/HTML, JSON backup, Markdown files), reset, autosave/backup.
8. Packaging config, icon, tests.

### Next / possible phases

1. **Sync & backup scheduling**: optional cloud/local sync, automatic backups, conflict handling.
2. **Editor power**: find & replace, multiple cursors, snippets, spellcheck UI, word/reading stats,
   focus/typewriter modes, custom keymap editing.
3. **Views**: tag/status saved searches, table/kanban/timeline views, graph/outline.
4. **Content**: more export formats (PDF, DOCX?), custom CSS/themes editor, asset/image paste,
   LaTeX/markdown import polish, sync of attachments.
5. **Platform**: Windows/Linux packaging polish, notarization/signing automation, auto-updates.
6. **Platform boundaries**: plugin/extension API, command customisation, themes distribution.
7. **Accessibility/i18n**: fuller a11y audit, translations, reduced-motion tuning.

---

## 8. Legal & clean-room note

- Inkwell is an original implementation. It does **not** contain Inkdrop's source code, assets,
  icons, templates, copy, or documentation text, and is not affiliated with or endorsed by the
  Inkdrop project or its owners.
- “Inkdrop” and its marks are the property of their respective owners. “Inkwell” is used as the
  name of this original project; if you redistribute it, review trademarks and choose a name that
  does not imply endorsement.
- All seed notes, template bodies, colour palettes and UI copy in this project were written
  originally for Inkwell (some content doubles as a feature tour).
- The code is released under the MIT license (see `LICENSE` / package metadata). User data stays
  local and private; the app makes no network calls by default.
- If you adapt this work, keep the clean-room boundary: do not copy Inkdrop code or brand assets,
  and document any inspired UI patterns as high-level observations rather than copied material.