# Inkwell

A personal, offline-first Markdown notebook for desktop, inspired by the three-pane,
keyboard-first workflow of [Inkdrop](https://www.inkdrop.app/). Inkwell is an original,
clean-room implementation: no Inkdrop code, assets, branding or content is included.

![Inkwell overview](docs/screenshots/overview.png)

- **Three panes** — notebooks/tags/statuses, a searchable note list, and a Markdown editor
  with live preview and split view.
- **Telescope** — one command palette with scoped sources for commands, notebooks, tags,
  headings and themes.
- **Real Markdown** — CodeMirror 6 editing, markdown-it preview with KaTeX, highlight.js,
  Mermaid, task lists, tables, note links and copy-code buttons.
- **Notes & organisation** — nested notebooks, coloured tags, statuses, pinning, trash with
  restore/permanent delete/empty trash, and full-text search with qualifiers and exclusions.
- **Templates** — 19 built-in templates plus your own; apply to the open note, create a new
  note, fork/customize, and recent usage.
- **8 themes** — four dark, four light, with per-appearance memory and live CSS theming.
- **Local-first** — a single atomic JSON file, autosave, automatic first-save backup, export/
  import of Markdown/JSON, and optional restore. No network calls by default.

## Requirements

- macOS 12+ (or Windows/Linux for the source; packaging is configured for macOS and Linux zip)
- Node.js 20.19+ (or 22+) and npm
- Electron 45, React 19, TypeScript 7, Vite 8, electron-vite 6, zustand 5

## Run from source

```bash
npm install
npm run dev      # electron-vite dev (renderer + main with hot reload)
```

Useful scripts:

```bash
npm run build        # build main/preload/renderer into out/
npm run start        # run the built app
npm run typecheck    # TypeScript checks for node + web configs
npm run package      # unsigned macOS build in dist/ (--dir)
npm run dist         # macOS DMG + zip (arm64/x64) via electron-builder
npm run test:e2e     # build, then run both end-to-end suites (Playwright _electron)
```

The app stores its workspace in `data.json` under the Electron `userData` directory
(by default `~/Library/Application Support/Inkwell`). Set `INKWELL_USER_DATA=/some/path`
to override it (useful for tests or portable setups).

## Quick start

1. On first run you get a demo workspace: a Welcome note, a Markdown showcase, a keyboard
   cheatsheet, a roadmap, and a few notes/notebooks/tags. Everything is editable; use
   Settings → Data & Backup → Reset Workspace to restore it.
2. Create a note with **⌘N** (Ctrl+N elsewhere), type a title, then Markdown in the editor.
   Switch with **⌘E** (preview) or **⌘P** (split).
3. Organise with the notebook tree (create/rename/delete via right-click or the ⌘⇧N new-notebook
   command), tags (the `+` in the editor meta row, or the Tags sidebar), and statuses (the dot
   menu in the meta row).
4. Search with the filter field: `tag:reference`, `book:projects`, `status:active`,
   `title:roadmap`, `body:mermaid`, `"quoted phrase"`, and `-tag:shortcuts` exclusions.
   In a notebook/status/tag view the scope chip switches the filter to all notes.
5. Open **⌘K** for Telescope. Type a prefix + Space to scope: `> ` commands, `b ` notebooks,
   `t ` tags, `#` headings in the current note, `h ` themes. Enter runs/opens, ⌘↵ uses the
   secondary action (e.g. create as workspace / search with tag / open as workspace), ⇧↵ the
   other (move current note / tag current note / move current note here).
6. Templates: **⌘T** or the palette command `Use Template…` opens the picker. Apply to the open
   note (⌘↵ creates a new note instead). In the Templates workspace you can customize/fork a
   built-in, rename, duplicate, delete and pin templates.
7. Back up: Settings → Data & Backup → Export Backup…; restore with Import Backup… (replaces
   the workspace after confirmation). Import Markdown files into an “Imported” notebook.
   Export a single note with its context menu → Export as Markdown… / Export as HTML….

### Search qualifiers

| Query | Matches |
| --- | --- |
| `tag:reference` | notes with that tag (id or name) |
| `book:projects` | the notebook and all its sub-notebooks (also by id/full path) |
| `status:active` | `none`, `active`, `onHold`, `completed`, `dropped` (words/IDs) |
| `title:roadmap` / `body:mermaid` | substring in the title / body |
| `"side-by-side"` | exact quoted phrase (case-insensitive) |
| `-tag:shortcuts` | exclusion (a query must contain at least one positive condition) |

Result cards highlight matches; qualifier chips appear while typing free words, and the scope
chip shows whether the filter is view-scoped or global.

## Keyboard shortcuts (macOS labels; Ctrl replaces ⌘ elsewhere)

| Action | Shortcut |
| --- | --- |
| New note / new notebook | ⌘N / ⌘⇧N |
| Template picker / Telescope / Preferences | ⌘T / ⌘K / ⌘, |
| Toggle sidebar / distraction-free | ⌘/ / ⌘⇧D |
| Toggle appearance / All Notes / Templates / Trash | ⌥⌘T / ⌘1 / ⌘2 / ⌘3 |
| Focus search / toggle search scope | ⌘⇧F / ⌥⌘⇧F |
| Preview / split / save | ⌘E / ⌘P / ⌘S |
| Copy note link | ⌥⌘L |
| Bold / italic / strikethrough / code / inline code | ⌘B / ⌘I / ⌘⇧X / ⌘⇧C / ⌥⌘C |
| Code block / H1–H4 / bullet & numbered lists / task / quote | ⌥⌘C / ⌥⌘1–4 / ⌘⇧7–9 / ⌘⇧. |
| Pin / duplicate / trash / select all | ⌘⇧P / ⌘D / ⌘⌫ / ⌘A |
| Back / forward (note history) | ⌘←/→ (Alt+←/→ elsewhere) |
| Editor formats | apply inside the editor (Markdown-aware); list view actions use the context menus |

The Keymap preferences tab lists every binding (39 entries) and where each applies. The native
menu displays accelerators but the renderer owns key handling, so behaviour is consistent
inside and outside the editor.

## Templates

Built-in templates cover planning, debugging, documentation, learning, productivity and
brainstorming (19 total). Each can define tags, a default status, an optional new-note title
with `{{date}}`/`{{time}}`/`{{datetime}}` tokens, and a Markdown body. Applying a template to a
note replaces the body, merges/creates tags, sets the status only if the note has none, and
keeps the title when non-empty. Creating from a template places the new note in the current
notebook (or last used notebook). Custom templates are notes flagged as templates; the
Templates workspace can edit, fork, rename, duplicate, delete and pin them, and recent
templates appear at the top of the picker.

## Data, backup & privacy

- Workspace: one JSON file (`{ version, savedAt, data }`) with notebooks, tags, notes and
  settings. Writes are atomic (temp file + rename); the first save of a session keeps
  `data.backup.json`.
- Autosave runs shortly after changes; the sidebar footer shows the save state and saves now
  when clicked (⌘S).
- Backup export is a complete JSON snapshot; import replaces the workspace after a confirmation
  dialog. Markdown imports strip YAML frontmatter, prefer a frontmatter title (leaving the body
  intact) or fall back to a leading `# H1` (which is removed and used as the title), and place
  notes in an “Imported” notebook.
- Everything stays on your machine by default. The app has no telemetry and makes no network
  calls; external links opened from notes are handed to the OS browser.

## Project structure

```
src/main/index.ts            Electron main: windows, menu, IPC, persistence, dialogs
src/preload/index.ts         contextBridge API exposed to the renderer
src/renderer/src/
  components/                sidebar, list, editor, preview, palette, pickers, templates,
                            settings, dialogs, context menu, toasts, shared UI
  store/useStore.ts          zustand store + actions/normalization
  store/selectors.ts         view filtering / note ordering
  lib/                       search, templates, markdown, notebooks, toc, fuzzy, shortcuts,
                            export, persistence, links, text, time, editor bridge
  data/                      seed workspace, built-in templates, themes/tag colours
  styles.css                 theme variables + all component styles
tests/                       Playwright _electron E2E suites (notes flows, backup/import/export)
tests/README.md              E2E usage/notes
docs/screenshots/            README screenshots
electron-builder.yml         packaging configuration
resources/                   app icon (png/icns)
tools/make-icon.mjs          regenerates resources/icon.png
CONTRIBUTING.md              contribution guide
CODE_OF_CONDUCT.md           community expectations
LICENSE                      MIT license + clean-room note
PLAN.md                      reverse-engineering notes, feature matrix, architecture, data model,
                            UI spec, roadmap, legal/clean-room notes
UI-GUIDE.md                 strict visual spec of the current UI (tokens, layout, chrome,
                            component rules, icon policy: Lucide 1.89.0 / gpuicn)
NATIVE-PLAN.md              decision record for the native (no webview) Rust rewrite
```

## Packaging & distribution

`electron-builder.yml` produces a macOS DMG + zip (arm64/x64) and a Linux zip, with the Inkwell
icon and a drag-to-Applications DMG layout. `npm run dist` builds and packages; `npm run package`
makes an unpackaged directory for quick inspection.

- Code signing and notarization are not configured with credentials. For public distribution,
  configure your Apple Developer identity/`notarize` settings (or distribute unsigned with the
  usual Gatekeeper warning).
- The packaged app is ASAR-wrapped and includes only `out/**`, `package.json` and the docs/icon
  referenced by the build; renderer dependencies are bundled.
- Unpackaged/dev runs may show an Electron warning about `unsafe-eval` (Mermaid/eval-style
  rendering needs it there); packaged builds use the app CSP and do not.

## Troubleshooting

- **Blank window / build errors:** run `npm run build` and `npm run typecheck`; ensure `out/`
  exists (the dev server builds on demand).
- **Data not saved / lost:** check the save status in the sidebar footer and the data path in
  Settings → Data & Backup (and About). Use Export Backup before experimenting with Reset.
- **Wrong theme/fonts after switching machines:** themes are stored per installation; the seed
  defaults are Midnight (dark) and Paper (light).
- **Tests fail with missing selectors:** run `npm run build` first; the suites expect the built
  app and a clean temporary user-data directory. Set `E2E_BASE` to choose a temp root.
- **Packaging errors on macOS:** ensure `resources/icon.icns` exists (regenerate with the
  icon script if needed) and that you have the required toolchain; try `npm run package` for a
  quicker unpackaged check.

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) and the
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request. Keep changes
focused, run `npm run typecheck`, `npm run build`, and `npm run test:e2e`, and do not
commit build artifacts, local data, or credentials. The project is clean-room: do not
include Inkdrop code/assets/branding/copied text; see [LICENSE](LICENSE) and
[PLAN.md](PLAN.md). Dependency overrides keep the toolchain patched — `npm audit`
should report 0 vulnerabilities.

## License & legal

Code: MIT (see [LICENSE](LICENSE)). All seed content, templates, palettes and UI copy in this
project are original. Inkwell is not affiliated with or endorsed by the Inkdrop project;
“Inkdrop” is the trademark of its respective owners. This is a clean-room, inspired
implementation — see `PLAN.md` for the full legal/clean-room note. Keep user data local and
export backups if you move machines.