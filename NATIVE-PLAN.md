# Native (no webview) port plan — framework decision

## Summary

The webview route is off the table. Inkwell must be rebuilt as a **completely native Rust application**, with no webview (no Electron, no Tauri, no WKWebView). The candidates are **Iced**, **GPUI**, and **Slint**. This document compares them against the requirements of the Inkwell feature set and recommends a choice, with an honest account of what "no UI compromise" can and cannot mean.

> **Caveat:** I could not verify current framework versions/APIs (web search is unavailable in this environment). The comparison is based on my training knowledge (early 2025). Validate every claim against the current docs of each crate before building.

---

## 1. What the app needs from a GUI framework

The current Inkwell (Electron + web UI) has a large feature set. A native rebuild must provide all of it. In framework terms, the app needs:

| Area | Required capability | Why it matters for framework choice |
| --- | --- | --- |
| Layout | Three panes (sidebar, note list, editor), resizable panes, drag regions | Frameworks must allow arbitrary nesting of resizable regions. |
| Lists/cards | Note cards with selection, multi-select, context menus, bulk bar | Needs custom list/card widgets with per-item actions. |
| Command palette | Fuzzy finder with scoped sources (commands, notebooks, tags, headings, themes) | Needs a fuzzy-matching view with keyboard navigation. |
| Editor | CodeMirror-like editing: syntax-aware editing, formatting shortcuts, task lists, note links (`[[...]]`), line/column status, distraction-free mode | Needs a text editor with extension points, or a custom editor view. |
| Preview | Live Markdown rendering: tables, task lists (clickable to edit source), KaTeX math, highlight.js code highlighting, Mermaid diagrams, note links, heading anchors | Needs a custom rendering pipeline (no framework ships these). |
| Search | Qualifiers (`book:`, `tag:`, `status:`, `title:`, `body:`), phrases, exclusions, scope chip, match highlighting | Needs a custom search/list filtering UI. |
| Data UI | Notebooks (nested), tags (colors), statuses, pinning, trash/restore/delete, templates (built-in + custom) | Needs tree/list/group widgets with context menus. |
| Chrome | Native window with traffic lights at (16,17), hidden-inset look, toasts, dialogs, themes (8 themes via CSS variables) | Needs window customization and a theming model. |
| Persistence | `data.json`, atomic writes, backup | Data layer is independent of GUI framework. |

**None of the candidate frameworks provides these out of the box.** Each gap must be filled with crates and custom views. The framework choice therefore hinges on how naturally the gaps can be filled. The visual design is specified in `UI-GUIDE.md`; the native rebuild must match that guide (including the icon policy: Lucide 1.89.0 names, provided natively via the gpuicn/`gpui-icons` crate).

---

## 2. Comparison

| Criterion | Iced | GPUI | Slint |
| --- | --- | --- | --- |
| **Design model** | Elm-like (retained, message-based) | Zed-style (retained, `View` trait, composable) | Declarative (Slint language, like QML) |
| **Layout system** | Container-based (`column`, `row`, `grid`), custom widths | Composable views, panels, splitters | Declarative hierarchy; less imperative control |
| **Widgets** | Button, Text, Input, ListView, OptionList, Table, etc. | Panels, lists, popovers, dialogs, toolbars, text editor core, scrollables | Text, Button, Panel, ListView, Input, etc. (via declarative DSL) |
| **Editor support** | None built-in; you must build a CodeMirror-like editor from scratch | Has a text editor core (Zed's editor) with extension points (syntax highlighting, indentation, keybindings) | None built-in |
| **Markdown preview** | None; need Rust crates | None; need Rust crates | None; need Rust crates |
| **Fuzzy palette** | None; need custom view | None; need custom view | None; need custom view |
| **Theming** | Style per widget (`text_color`, `background_color`, …) | CSS-like `Style` (Zed's styling) | Theme via Slint theming |
| **macOS support** | Yes (via winit) | Yes (via winit) | Yes (winit backend) |
| **Maturity/stability** | Highest (mature since ~2018) | Low (heavy development, API churn) | Medium (mature for declarative UIs) |
| **Performance focus** | Good (wgpu renderer) | High (Zed's focus) | Medium |
| **Ecosystem for needed crates** | Decent (winit, wgpu, etc.) | Growing (Zed's crates) | Decent (winit, etc.) |
| **Best fit for this app** | Poor–fair (most custom work) | **Best** (panel/editor-centric) | Poor (rigid for custom interactions) |

---

## 3. Detailed assessment

### Iced
- **Strengths:** stable, cross-platform (Windows, macOS, Linux, Web/WASM), Elm-like model is learnable, good documentation, decent widget set for simple layouts.
- **Weaknesses for Inkwell:**
  - No editor widget: the CodeMirror-like editor (syntax highlighting, task lists, note links, formatting shortcuts, line/col status) must be built from scratch. That is the single largest piece of work.
  - No markdown preview pipeline (KaTeX, highlight.js, Mermaid) — must be built with crates.
  - No fuzzy palette — must be built.
  - Drag regions and custom window chrome must be hand-built on top of winit.
  - Matching the current CSS-driven visuals (spacing, fonts, colors, 8 themes) is essentially impossible; you will re-create the design language in Iced's style system, which will look different.

### GPUI
- **Strengths:** designed for editor-centric apps (Zed). Provides: panels, lists, popovers, dialogs, toolbars, a text editor core with extension points (syntax highlighting, indentation, keybindings), async runtime, and a Zed-like CSS styling system. This maps well onto the Inkwell needs: three panes (sidebar/list/editor), a palette (custom view but with existing list/popup primitives), dialogs/toasts (GPUI has dialog/popup support), and a text editor that can host CodeMirror-like extensions.
- **Weaknesses:**
  - Very young; API churn; not stable enough for production planning.
  - Still no built-in markdown preview (KaTeX/highlight.js/Mermaid) or fuzzy palette; those must be custom views.
  - The editor core may not directly support every CodeMirror behavior (task lists, note links, formatting commands) without custom extensions.

### Slint
- **Strengths:** declarative; good for standard app layouts; faster to write for simple UIs; cross-platform.
- **Weaknesses for Inkwell:**
  - Poor fit for the required interactions: a live Markdown preview with clickable task checkboxes, a CodeMirror-like editor, a fuzzy palette with scoped sources, custom context menus, drag regions.
  - Rigid; you would end up fighting the framework to reproduce the needed behavior.

---

## 4. Recommendation

**Recommended: GPUI.**

Rationale:

1. The Inkwell app is editor-centric (a Markdown editor with live preview is the centerpiece). GPUI was built for exactly this kind of app (Zed is a code editor). It gives you the most infrastructure for panels, lists, dialogs, and a text editor with extension points.
2. It minimizes the amount of custom UI you must write for the shell (three panes, note list, editor, preview, palette, dialogs, toasts), leaving the biggest unknowns — the markdown rendering pipeline and the CodeMirror-like editor features — as explicit, isolated work items.
3. Iced would require you to build nearly everything custom (editor, markdown pipeline, palette, drag regions, dialogs), so it is a fallback if GPUI's instability is unacceptable.
4. Slint is the least suitable.

**Decision rule for the future:** if you need the highest chance of functional parity with the current app, choose GPUI. If you prioritize stability and can accept a much larger custom build, choose Iced. Slint is not recommended for this feature set.

---

## 5. High-level architecture for the native rewrite (GPUI-based)

```
Native shell (Rust, GPUI)
 ├─ Window / menu (traffic lights at 16,17; hidden-inset look)
 ├─ Sidebar (All Notes, Pinned, Templates, Notebooks tree, Status, Tags, workspace banner, save status, footer)
 ├─ Note list (title, new-note button, Filter search, qualifier chips, bulk bar, trash toolbar, cards, footer)
 ├─ Editor pane (trash banner, title, mode segmented control, meta row, format toolbar, editor, status bar, distraction-free)
 ├─ Preview pane (Markdown rendering: tables, task lists, KaTeX, highlight.js, Mermaid, note links)
 ├─ Overlays: CommandPalette (Telescope), TemplatePicker, ContextMenu, Dialogs, Toasts
 ├─ Data layer (JSON persistence, unchanged logic from the Electron version)
 └─ State: one store (zustand-equivalent; GPUI apps often use an observable store)
```

Each pane is a GPUI view; cross-pane communication via a shared state store (e.g., a simple observable map or GPUI's `App` model).

---

## 6. Major re-implementation work items (the real challenge)

These are required no matter which framework is chosen:

| Gap | Suggested Rust crate(s) / approach |
| --- | --- |
| Markdown parsing | `pulldown-cmark` (CommonMark), `comrak` (GitHub Flavored), or `markdown` crate |
| Syntax highlighting (code blocks) | `syntect` (or `highlight` crate if available) |
| Fuzzy matching (palette, search) | `fuzzy` crate (or `stringex`/`substr` alternatives) |
| KaTeX math | **No mature Rust port** — options: re-implement a subset, use a WASM host (not allowed if no webview), or drop/replace |
| Mermaid diagrams | **No mature Rust port** — same options as KaTeX |
| Task lists, note links, formatting commands | Custom editor extensions (GPUI) or custom editor view (Iced) |
| Theming | Replace the CSS-variable system with the chosen framework's style system; recreate the 8 themes |

In addition to crates, each gap needs UI work (e.g., a custom view for the preview, a custom palette view, editor extensions for CodeMirror behaviors).

## 7. What "no UI compromise" can and cannot mean

Honest assessment:

- **Functional parity is achievable in principle** (same features, same data model, same workflows) but requires the full re-implementation above.
- **Pixel-identical visual parity is not achievable.** The current UI is defined by a large CSS file (`styles.css`) with custom spacing, fonts, colors, and drag regions. None of Iced/GPUI/Slint will reproduce it exactly. You will have to re-create the design language in the chosen framework's style system, and some visual differences are unavoidable.
- The best you can do is preserve the information architecture (which pane shows what, ordering rules, interactions) and approximate the look.

---

## 8. Open questions / risks

- GPUI's API stability by the time you start building.
- Availability of Rust crates for KaTeX/highlight.js/Mermaid (or the decision to drop/replace them).
- Whether GPUI's editor core can be extended to cover CodeMirror's behaviors (task lists, note links, formatting shortcuts).
- The total effort (likely months to years for full parity).

---

## 9. Bottom line

- **Best choice for the feature set: GPUI** (editor-centric, panel-based, best match for the Inkwell's three-pane + editor + preview architecture).
- **Alternative: Iced** if stability is paramount and you accept building nearly everything custom.
- **Slint: not recommended** for this app.
- Regardless of choice, the markdown rendering pipeline and the CodeMirror-like editor are the biggest risks; they are not solved by any of the three frameworks.

If you want, I can go deeper on any of these (e.g., sketch the GPUI-based module breakdown or the markdown pipeline crates). Also note: the earlier `PORT-PLAN.md` (Swift + WKWebView) is now superseded by this no-webview decision. You may want to delete `PORT-PLAN.md` to avoid confusion.
