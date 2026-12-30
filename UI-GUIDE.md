# Inkwell UI design guide (strict spec)

This document specifies the current Inkwell UI exactly, so a native (Rust) re-implementation can reproduce it without visual changes. It is the authoritative summary of `src/renderer/src/styles.css`, `src/renderer/src/data/themes.ts`, and the component markup. Where the stylesheet is the final source of truth, this guide points to it. (The Electron source tree is preserved in the git history — branch `main` — if the exact stylesheet or component markup is needed; the working tree contains only the native Rust port under `native/`.)

**Icon policy (explicit):** All UI icons come from **Lucide** (the app uses `lucide-react` ^1.97.0). The replacement library, **gpuicn**, provides the Lucide 1.89.0 icon set (2,181 icons) as Rust names. Icon names carry over for icons present in both versions (e.g., `SquarePen` → the `gpui-icons` Rust name for `SquarePen`). No icon set changes.

---

## 0. Global design tokens (dark default: `midnight`)

Defined in `src/renderer/src/styles.css` (`:root`) and mirrored in `src/renderer/src/data/themes.ts`. These are CSS custom properties; every component consumes them.

### Colors (midnight / `midnight` theme)

| Token | Value |
| --- | --- |
| `--bg-sidebar` | `#14151b` |
| `--bg-list` | `#191b22` |
| `--bg-editor` | `#1e2029` |
| `--bg-elevated` | `#262935` |
| `--bg-input` | `#22242e` |
| `--bg-code` | `#16181f` |
| `--bg-code-header` | `#1f222c` |
| `--bg-hover` | `rgba(230, 232, 239, 0.07)` |
| `--bg-hover-strong` | `rgba(230, 232, 239, 0.12)` |
| `--bg-active` | `rgba(93, 123, 245, 0.17)` |
| `--bg-active-neutral` | `rgba(230, 232, 239, 0.09)` |
| `--bg-pressed` | `rgba(230, 232, 239, 0.14)` |
| `--border` | `rgba(255, 255, 255, 0.08)` |
| `--border-subtle` | `rgba(255, 255, 255, 0.05)` |
| `--border-strong` | `rgba(230, 232, 239, 0.22)` |
| `--text` | `#e6e8ef` |
| `--text-2` | `#a6acbd` |
| `--text-3` | `#70768a` |
| `--text-4` | `rgba(112, 118, 138, 0.62)` |
| `--accent` | `#5d7bf5` |
| `--accent-contrast` | `#ffffff` |
| `--accent-soft` | `rgba(93, 123, 245, 0.16)` |
| `--accent-softer` | `rgba(93, 123, 245, 0.09)` |
| `--accent-text` | `#8ea4f8` |
| `--danger` | `#f0616d` |
| `--danger-soft` | `rgba(240, 97, 109, 0.14)` |
| `--danger-text` | `#f58d96` |
| `--success` | `#3fbf8f` |
| `--success-soft` | `rgba(63, 191, 143, 0.14)` |
| `--warning` | `#e5a54b` |
| `--warning-soft` | `rgba(229, 165, 75, 0.14)` |
| `--selection` | `rgba(93, 123, 245, 0.30)` |
| `--editor-bg` | `#1e2029` |
| `--editor-text` | `#e6e8ef` |
| `--editor-caret` | `#8ea6ff` |
| `--editor-line` | `rgba(255, 255, 255, 0.032)` |
| `--editor-gutter` | `#565c70` |
| `--editor-selection` | `rgba(93, 123, 245, 0.34)` |
| `--syn-keyword` | `#bb9af7` |
| `--syn-string` | `#9ece6a` |
| `--syn-number` | `#ff9e64` |
| `--syn-comment` | `#5c6378` |
| `--syn-function` | `#7aa2f7` |
| `--syn-variable` | `#c0caf5` |
| `--syn-type` | `#2ac3de` |
| `--syn-tag` | `#f7768e` |
| `--syn-attr` | `#e0af68` |
| `--syn-operator` | `#89ddff` |
| `--syn-punctuation` | `#8b93a7` |
| `--syn-heading` | `#82aaff` |
| `--syn-link` | `#7dcfff` |
| `--syn-url` | `#7dcfff` |
| `--syn-meta` | `#e0af68` |
| `--syn-property` | `#73daca` |
| `--syn-literal` | `#ff9e64` |
| `--syn-inserted` | `#9ece6a` |
| `--syn-deleted` | `#f7768e` |
| `--syn-invalid` | `#ff5370` |
| `--status-active` | `#5d8bf4` |
| `--status-onHold` | `#e0af68` |
| `--status-completed` | `#4db88a` |
| `--status-dropped` | `#e06c75` |
| `--status-none` | `#70768a` |
| `--preview-heading` | `#e6e8ef` |
| `--preview-link` | `#7aa2f7` |
| `--preview-quote` | `#5d7bf5` |
| `--preview-hr` | `rgba(255, 255, 255, 0.12)` |
| `--shadow-sm` | `0 1px 2px rgba(0, 0, 0, 0.35)` |
| `--shadow-md` | `0 6px 18px rgba(0, 0, 0, 0.38), 0 1px 2px rgba(0, 0, 0, 0.3)` |
| `--shadow-lg` | `0 24px 64px rgba(0, 0, 0, 0.55), 0 4px 14px rgba(0, 0, 0, 0.4)` |
| `--overlay` | `rgba(4, 5, 9, 0.58)` |
| `--scrollbar` | `rgba(255, 255, 255, 0.14)` |
| `--scrollbar-hover` | `rgba(255, 255, 255, 0.24)` |
| `--hl-bg` | `rgba(229, 165, 75, 0.32)` |
| `--kbd-bg` | `rgba(230, 232, 239, 0.09)` |
| `--kbd-border` | `rgba(230, 232, 239, 0.14)` |

### Typography

| Token | Value |
| --- | --- |
| `--font-ui` | `-apple-system, BlinkMacSystemFont, 'SF Pro Text', 'Inter', 'Segoe UI', Roboto, Helvetica, Arial, sans-serif` |
| `--font-mono` | `'JetBrains Mono', 'SF Mono', ui-monospace, Menlo, Monaco, Consolas, 'Liberation Mono', monospace` |

### Radii & layout constants

| Token | Value |
| --- | --- |
| `--radius-sm` | `5px` |
| `--radius` | `7px` |
| `--radius-lg` | `10px` |
| `--radius-xl` | `14px` |
| `--sidebar-w` | `232px` |
| `--list-w` | `318px` |
| `--titlebar-h` | `46px` |

### Themes

8 themes, defined in `src/renderer/src/data/themes.ts`: `midnight`, `graphite`, `nord`, `everforest` (dark), and `paper`, `solarized-light`, `sepia`, `lilac` (light). Each overrides the tokens above. The default is `midnight`.

---

## 1. Window chrome

- Window size: **1360 ± resize**, min **1000 × 640**.
- macOS hidden-inset style: no title bar; traffic lights at **(x: 16, y: 17)**.
- Window background: `#1b1d26` initially; updated by `setWindowAppearance` on theme change.
- Drag regions: `.drag-region { -webkit-app-region: drag; }` and `.no-drag { -webkit-app-region: no-drag; }` (Chromium-only; in the native port this must be re-implemented).
- The app root gets a platform class (`.platform-darwin`) and appearance/theme dataset attributes.

---

## 2. Layout

Three panes, flex row:

- **Sidebar** — width `var(--sidebar-w)` (232px).
- **Note list** — width `var(--list-w)` (318px).
- **Editor pane** — fills remaining width.

The titlebar height is `--titlebar-h` (46px) where present.

---

## 3. Sidebar spec (key rules)

- Sections: All Notes / Pinned / Templates (with counts); Notebooks (heading + search + new buttons); Status (No status, Active, On Hold, Completed, Dropped); Tags (colour dots).
- Rows use `.side-row` (CSS padding: `0 8px`; height 28px; radius 6px; font-size 13px). Notebook rows additionally carry an inline `padding-left: 6 + depth * 14`.
- Footer: save status (click to save now).
- Workspace banner when a workspace is active.

Full detail: `src/renderer/src/components/Sidebar.tsx` + `.side-row` styles in `styles.css`.

---

## 4. Note list spec (key rules)

- Header: list title + new-note button (`.icon-btn`).
- Filter search input with clear button; qualifier chips (book:, tag:, status:, title:, body:) appear while typing free words.
- Bulk bar (multi-select actions) and trash toolbar (in Trash view).
- Cards: `.note-item` with title, excerpt, meta (status dot, notebook, tags, pin).
- Footer: counts and hints.

Full detail: `src/renderer/src/components/NoteList.tsx` + `.note-item`, `.bulk-bar`, `.trash-toolbar` styles in `styles.css`.

---

## 5. Editor pane spec (key rules)

- Trash banner (Restore / Restore to… / Delete…) when the note is trashed.
- Title input (`.editor-title-input`).
- Mode segmented control: Edit / Split / Preview.
- Meta row: notebook menu, status menu, tag editor, read-only indicator.
- Format toolbar (bold, italic, strike, code, inline code, code block, link, lists, task, quote, H1–H4).
- Status bar: mode, line/column, words, chars.
- Distraction-free mode hides sidebar/list.

Full detail: `src/renderer/src/components/EditorPane.tsx` + format toolbar styles.

---

## 6. Overlays (z-index layers)

- Modal dialogs: z-index 900.
- Command palette (Telescope): z-index 950.
- Link picker: z-index 960.
- Context menu: z-index 1000.
- Toasts: z-index 1100.

Escape handling: palette Esc → clear query (first) then close (second); dialogs Esc → cancel/close.

---

## 7. Icons

All icons are Lucide names (imported from `lucide-react`, ^1.97.0). The gpuicn library provides the Lucide 1.89.0 icon set (2,181 icons) as Rust names; icon names carry over for icons present in both versions. UI icons used in the shell (components) include, among others: `Search`, `Plus`, `X`, `SquarePen`, `PanelLeftOpen`, `PanelLeftClose`, `Check`, `CheckCircle2`, `CheckSquare`, `AlertTriangle`, `Info`, `Command`, `LayoutTemplate`, `Link2`, `FileText`, `FilePlus2`, `ChevronDown`, `ChevronRight`, `Copy`, `CornerDownLeft`, `Ellipsis`, `Eye`, `Flag`, `Home`, `Inbox`, `Book`, `BookOpen`, `Bookmark`, `Layers`, `List`, `ListOrdered`, `ListTodo`, `Palette`, `Settings`, `SlidersHorizontal`, `Sparkles`, `Star`, `Sun`, `Moon`, `Trash2`, `Zap`, `Code`, `Terminal`, `Database`, `Folder`, `Tag`, `Hash`, `Calendar`, etc.

Seed/content icons (notebook/tag icons) also come from the same Lucide set.

The authoritative icon list is in the source imports (`src/renderer/src/components/*.tsx`). gpuicn names are the same as the Lucide names (Rust-ified).

---

## 8. Behavior notes that affect visuals

- Task list checkboxes: clickable in live preview; they edit the source (flip the marker), skipping fenced code blocks. In read-only previews, inputs are non-interactive.
- Search match highlighting: `.search-hit` spans.
- Palette source scoping: prefix + Space (`> `, `b `, `t `, `# `, `h `).
- Exclusion-only searches return 0 results (by design).

Full behavior spec: `src/renderer/src/lib/search.ts`, `src/renderer/src/components/CommandPalette.tsx`, `src/renderer/src/lib/markdown.ts`.

---

## 9. Using the gpuicn icon library

The current icon set is Lucide (the app uses `lucide-react` ^1.97.0). gpuicn ships the Lucide 1.89.0 icon set (2,181 icons) as Rust names. To use them natively:

1. Add the `gpui-icons` crate (the Rust binding that renders the original Lucide SVGs with GPUI, on native targets).
2. Reference each icon by its **Lucide name** (Rust-ified). Example mapping: `SquarePen` → the Rust name for `SquarePen`; `Search` → the Rust name for `Search`; `Check` → the Rust name for `Check`.
3. No icon set changes: the same glyph, same stroke width, same size, same color tokens (`--text-2`, `--accent-text`, etc.) as today.

The authoritative list of icons used in the shell is in the source imports (`src/renderer/src/components/*.tsx`).

## 10. Component style specs (extracted from `styles.css`)

These are the authoritative numbers for the shell components. Where an earlier section gives a rule of thumb, these values win.

| Selector | Rule |
| --- | --- |
| `.side-row` | `display: flex; align-items: center; gap: 8px; height: 28px; width: 100%; padding: 0 8px; border-radius: 6px; font-size: 13px; font-weight: 500; color: var(--text-2)`. |
| `.side-row.is-active` | `background: var(--bg-active); color: var(--text)`. |
| `.note-item` | `display: flex; flex-direction: column; gap: 4px; padding: 10px 10px 10px 11px; border-radius: 8px; border: 1px solid transparent; cursor: default; position: relative; flex: none; transition: background 0.08s ease`. |
| `.btn` | `display: inline-flex; align-items: center; justify-content: center; gap: 6px; height: 32px; padding: 0 13px; border-radius: 7px; font-size: 13px; font-weight: 500; color: var(--text); background: var(--bg-hover); border: 1px solid transparent; white-space: nowrap; user-select: none`. |
| `.icon-btn` | `display: inline-grid; place-items: center; width: 28px; height: 28px; border-radius: 6px; color: var(--text-2); flex: none`. |
| `.menu-item` | `display: flex; align-items: center; gap: 8px; width: 100%; height: 28px; padding: 0 8px 0 6px; border-radius: 6px; font-size: 12.5px; color: var(--text); text-align: left`. |
| `.format-btn` | `width: 27px; height: 26px; display: grid; place-items: center; border-radius: 5px; color: var(--text-2)`. |
| `.kbd` | `min-width: 18px; height: 19px; padding: 0 5px; border-radius: 4px; background: var(--kbd-bg); border: 1px solid var(--kbd-border); font-size: 10.5px; font-weight: 500; color: var(--text-2); line-height: 1; white-space: nowrap; letter-spacing: 0.01em; flex: none; vertical-align: middle`. |
| `.status-dot` | `display: inline-block; width: 8px; height: 8px; border-radius: 50%; flex: none`. |
| `.list-title` | `font-size: 14px; font-weight: 700; letter-spacing: -0.01em; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0`. |
| `.editor-title-input` | `flex: 1; min-width: 0; height: 32px; padding: 2px 0; background: transparent; border: none; outline: none; font-size: 21px; font-weight: 700; letter-spacing: -0.025em; line-height: 1.3; color: var(--text); user-select: text`. |
| `.format-toolbar` | `display: flex; align-items: center; flex-wrap: wrap; gap: 2px; row-gap: 4px; padding: 0 24px 8px 24px; flex: none`. |
| `.bulk-bar` | `flex: none; display: flex; align-items: center; gap: 3px; margin: 0 10px 6px; padding: 4px 4px 4px 10px; border-radius: 7px; background: var(--accent-soft); border: 1px solid color-mix(in srgb, var(--accent) 24%, transparent)`. |
| `.trash-toolbar` | `flex: none; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 0 14px 8px; font-size: 11.5px; color: var(--text-3)`. |
| `.palette-item` | `display: flex; align-items: center; gap: 10px; min-height: 42px; padding: 6px 10px; border-radius: 8px; cursor: default; transition: background 0.06s ease`. |
| `.palette-input` | `flex: 1; min-width: 0; height: 32px; background: transparent; border: none; outline: none; font-size: 15.5px; font-weight: 450; letter-spacing: -0.005em; color: var(--text); user-select: text`. |
| `.toast` | `pointer-events: auto; display: flex; align-items: center; gap: 9px; min-height: 40px; max-width: 100%; padding: 8px 8px 8px 12px; background: var(--bg-elevated); border: 1px solid var(--border); border-radius: 10px; box-shadow: var(--shadow-md); font-size: 12.5px; color: var(--text)`. |
| `.editor-status` | `flex: none; height: 27px; display: flex; align-items: center; gap: 14px; padding: 0 16px; border-top: 1px solid var(--border-subtle); font-size: 11px; color: var(--text-3); font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; background: var(--bg-editor)`. |
| `.sidebar` (book rows) | Notebook rows use inline `padding-left: 6 + depth * 14` (see `Sidebar.tsx`); top-level rows otherwise match `.side-row`. |

### 10.1 Notes on the source of truth

- `src/renderer/src/styles.css` is the final source of truth for these numbers.
- Component markup (`src/renderer/src/components/*.tsx`) shows how the classes combine (e.g., `.side-row` + `.book-row` + inline `paddingLeft`).
