# Inkwell

A personal, offline-first Markdown notebook for desktop, inspired by the three-pane,
keyboard-first workflow of [Inkdrop](https://www.inkdrop.app/). Inkwell is an original,
clean-room implementation: no Inkdrop code, assets, branding or content is included.

![Inkwell overview](docs/screenshots/overview.png)

- **Three panes** — notebooks/tags/statuses, a searchable note list, and a native Rust editor
  (GPUI) with live preview and split view.
- **Telescope** — global fuzzy search for notes, notebooks, tags, commands and keyboard shortcuts
  (`> `, `b `, `t `, `# `/`n ` prefixes).
- **Real Markdown** — pulldown-cmark preview (tables, task lists, footnotes, math source
  blocks, wiki links) with syntect-highlighted code, clickable task checkboxes and a note
  link picker. Mermaid diagrams use Rusty Mermaid and LaTeX uses RaTeX.
  Both run in Rust without a browser or helper process. GPUI draws diagram
  labels and displays cached typeset images. Diagrams include zoom controls
  and horizontal scrolling.
- **Notes & organisation** — nested notebooks, coloured tags, statuses, pinning, trash with
  restore/permanent delete/empty trash, workspaces, and full-text search with qualifiers.
- **Templates** — 19 built-in templates plus your own; create/apply, fork/customize, edit
  custom templates in the Templates workspace, and recent usage.
- **8 themes** — four dark, four light, with per-appearance memory.
- **Local-first** — a single atomic JSON file, autosave, first-save backup, and Markdown/JSON
  export/import (files, folders and backups) via native file dialogs. No network calls.

## Requirements

- Rust stable (edition 2024) and Cargo. The app targets macOS with GPUI's macOS backend.
- The original Electron app lives on branch `main`; it needs Node 20+/npm and the toolchain
  listed there. This branch is the native Rust port.

## Run from source

```bash
cargo run --release      # build and run the native app
cargo test               # unit tests (parser, search, templates, persistence)
cargo build --release    # optimized binary in target/release/
```

The workspace is stored in `data.json` (next to the data directory, or under
`$INKWELL_USER_DATA` when set), with `data.backup.json` kept from the first save. Set
`INKWELL_USER_DATA=/some/path` to override it (useful for tests or portable setups).

The Electron app's npm scripts (`npm run dev`, `npm run build`, `npm run dist`,
`npm run test:e2e`) apply to branch `main`, not to this native branch.

## Quick start

1. On first run you get a demo workspace: a Welcome note, a Markdown showcase, a keyboard
   cheatsheet, a roadmap, and a few notes/notebooks/tags. Everything is editable; use
   Settings → Data & Backup → Reset Workspace to restore it.
2. Create a note with **⌘N** (Ctrl+N elsewhere), type a title, then Markdown in the editor.
   Switch with **⌘E** (preview) or **⌘⇧E** (split).
3. Organise with the notebook tree (create/rename/delete via right-click or the ⌘⇧N new-notebook
   command), tags (the `+` in the editor meta row, or the Tags sidebar), and statuses (the dot
   menu in the meta row).
4. Search with the filter field: `tag:reference`, `book:projects`, `status:active`,
   `title:roadmap`, `body:mermaid`, `"quoted phrase"`, and `-tag:shortcuts` exclusions.
   In a notebook/status/tag view the scope chip switches the filter to all notes.
5. Open **⌘⇧P** (Ctrl+Shift+P on Windows and Linux) for Telescope. Search across the workspace by
   note title or contents, notebook, tag, command name, or a shortcut like `Cmd+K` on macOS or `Ctrl+K` on Windows and Linux.
   Add a prefix and space to narrow the results: `n ` notes, `b ` notebooks, `t ` tags,
   `> ` commands, or `k ` keyboard shortcuts. Enter opens the result or runs the command.
6. Templates: **⌘T** opens the picker with search, a preview and recent templates. In the
   Templates view you can create/edit custom templates, fork built-ins, and duplicate/delete
   them; clicking a built-in creates a note.
7. Back up: Settings → Data & Backup → Export Backup…; restore with Import Backup… (replaces
   the workspace after confirmation). Import Markdown files or a whole folder; frontmatter
   `title`, `tags`, `status` and `notebook:` are honored. Export a note from its context menu
   → Export as Markdown… / Export as HTML….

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

### Pasting images

Copy an image or an image file in Finder, then paste into the note body with **⌘V** (Ctrl+V
elsewhere). The Markdown editor inserts an image reference. Preview and Side-by-side mode display
the image. Pasted images are stored in the workspace and included in JSON backups and Markdown
and HTML exports.

## Keyboard shortcuts (macOS labels; Ctrl replaces ⌘ elsewhere)

| Action | Shortcut |
| --- | --- |
| New note / new notebook | ⌘N / ⌘⇧N |
| Template picker / Telescope / Preferences | ⌘T / ⌘⇧P / ⌘, |
| Toggle sidebar / distraction-free | ⌘/ / ⌘⇧D |
| Toggle appearance / All Notes / Templates / Trash | ⌘⇧Y / ⌘1 / ⌘2 / ⌘3 |
| Focus search / toggle search scope | ⌘⇧F / ⌥⌘⇧F |
| Preview / split / save | ⌘E / ⌘⇧E / ⌘S |
| Copy note link | ⌘⇧O |
| Bold / italic / strikethrough / code / inline code | ⌘B / ⌘I / ⌘⇧X / ⌘⇧C / ⌥⌘C |
| Code block / H1–H4 / bullet & numbered lists / task / quote | ⌥⌘C / ⌥⌘1–4 / ⌘⇧7–9 / ⌘⇧. |
| Toggle pin / unpin | ⌘K |
| Duplicate / trash / select all | ⌘D / ⌘⌫ / ⌘A |
| Delete permanently (Trash only, with confirmation) | ⌘⇧⌫ |
| Back / forward (note history) | ⌘←/→ (Alt+←/→ elsewhere) |
| Editor formats | apply inside the editor (Markdown-aware); list view actions use the context menus |

The Keymap preferences tab lists the current bindings. The app handles key events natively,
and editor formats apply while the body editor is focused.

## Templates

Built-in templates cover planning, debugging, documentation, learning, productivity and
brainstorming (19 total). Each can define tags, a default status, an optional new-note title
with `{{date}}`/`{{time}}`/`{{datetime}}` tokens, and a Markdown body. Applying a template to a
note replaces the body, merges/creates tags, sets the status only if the note has none, and
keeps the title when non-empty. Creating from a template places the new note in the current
notebook (or last used notebook). Custom templates are notes flagged as templates; the
Templates view can create/edit them, fork built-ins, and duplicate/delete them, and recent
templates appear at the top of the picker.

## Data, backup & privacy

- Workspace: one JSON file (`{ version, savedAt, data }`) with notebooks, tags, notes and
  settings. Writes are atomic (temp file + rename); the first save of a session keeps
  `data.backup.json`. The active workspace (a notebook) is stored in settings and restored on
  startup; while it is active, note views are scoped to that notebook and its sub-notebooks.
- Autosave runs shortly after changes; the sidebar footer shows the save state and saves now
  when clicked (⌘S).
- Backup export is a complete JSON snapshot; import replaces the workspace after a confirmation
  dialog. Markdown imports (files or a folder) use the current/last notebook unless a
  `notebook:` frontmatter path matches, read frontmatter `title`/`tags`/`status`, and keep the
  body intact (falling back to a leading `# H1` or the filename for the title).
- Everything stays on your machine by default. The app has no telemetry and makes no network
  calls; external links opened from notes are handed to the OS browser.

## Project structure

The working tree contains the native Rust port (GPUI + gpui-icons). The original
Electron source is preserved in the git history (branch `main`).

```
Cargo.toml                  Rust package manifest (gpui, gpui-platform, gpui-icons, serde)
Cargo.lock                  lockfile
src/main.rs                 native entry point
src/app/mod.rs              GPUI shell state and application startup
src/app/sidebar.rs          workspace navigation and sidebar controls
src/app/note_list.rs        note and template lists
src/app/editor_view.rs      editor layout, toolbar, and mode controls
src/app/markdown.rs         Markdown preview rendering
src/app/rich_preview.rs     Native Mermaid and LaTeX rendering and cache
src/app/settings.rs         preferences and theme settings
src/app/                    shortcuts, dialogs, menus, overlays, and workspace actions
src/data.rs                 data model + seed loading
src/theme.rs                the 8 themes (shell tokens)
src/persist.rs              data.json load/save (atomic write, backup on first save)
src/seed.json               first-run workspace seed (notebooks, tags, notes, settings)
PLAN.md                    reverse-engineering notes, feature matrix, architecture, data model
UI-GUIDE.md                 strict visual spec (tokens, layout, chrome, component rules, icon policy)
NATIVE-PLAN.md             decision record for the native (no webview) Rust rewrite
README.md, LICENSE, CONTRIBUTING.md, CODE_OF_CONDUCT.md
tests/ (in git history)   Electron E2E suites (not ported yet)
docs/screenshots/          README screenshots (from git history)
```

## Packaging & distribution

The canonical application identifier is `INKWELL_APP_ID` in `CMakeLists.txt`.
It supplies the macOS bundle identifier, Debian package name and Linux desktop
file name, and Windows installer registry key. Future platform packages should
use this same value wherever the platform supports an application identifier.

Install Rust and CMake, then run `make package` on the destination platform.
The output is written to `build/`:

- macOS: a DMG containing Inkwell.app.
- Windows: an EXE installer (requires NSIS on the build machine).
- Linux: a Debian package (requires `dpkg-deb` and `dpkg-shlibdeps`).

For platform and architecture selection, use `make build-mac ARCH=arm`,
`make build-win ARCH=x86`, or `make build-linux ARCH="x86 arm"`. Here `x86`
means 64-bit x86 and `arm` means 64-bit ARM. Omit `ARCH` for the host
architecture. Install any needed Rust targets with `rustup target add <triple>`;
other compiler, linker, system library, and packaging dependencies must also be
available for that architecture. Artifacts are placed under
`build/<platform>/<architecture>/`.

`make build-all ARCH="x86 arm"` builds the selected architectures for the
current host and reports the other platforms as unbuilt, returning a failure
status. Run it on macOS, Windows and Linux hosts (or platform-specific CI
runners) for the full matrix. Cross-platform builds are not configured.

`make build` compiles without packaging. On systems without Make, run
`cmake -S . -B build`, `cmake --build build --config Release`, then
`cmake --build build --config Release --target package`.

The native app currently targets macOS. The Windows and Linux installer
configuration is a starting point and requires a working native GPUI build and
its system dependencies; these platforms have not been verified. Building on
macOS does not produce Windows or Linux installers. Optional Rust targets can be
set with `-DINKWELL_CARGO_TARGET=<target-triple>` in `CMAKE_ARGS`, but CMake
does not install cross-compilers or change the installer platform. Signing and
macOS notarization are not configured.

## Troubleshooting

> The npm/Electron commands below apply to branch `main`; for the native app use
> `cargo build --release` / `cargo test`.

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
