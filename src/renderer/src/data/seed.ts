import type { Notebook, Note, PersistedData, Settings, Tag } from '../types'
import { DEFAULT_THEME_ID } from './themes'

export function defaultSettings(): Settings {
  return {
    themeId: DEFAULT_THEME_ID,
    lastThemeByAppearance: { dark: DEFAULT_THEME_ID, light: 'paper' },
    editorMode: 'edit',
    editorFont: 'mono',
    editorFontSize: 14,
    editorLineHeight: 1.7,
    showLineNumbers: true,
    lineWrapping: true,
    showToolbar: true,
    spellcheck: false,
    defaultStatus: 'none',
    recentTemplates: [],
    lastBookId: 'book-inbox',
    lastNoteId: 'note-welcome',
    collapsedBooks: {},
    sortOrder: 'updated',
    sidebarVisible: true
  }
}

/**
 * First-run workspace. All content is original and written to double as a tour of the app:
 * the welcome note, a Markdown showcase, a shortcut cheatsheet, a roadmap and a few ordinary notes.
 */
export function createSeedData(now: number = Date.now()): PersistedData {
  const MIN = 60_000
  const HOUR = 60 * MIN
  const DAY = 24 * HOUR

  const notebooks: Notebook[] = [
    { id: 'book-inbox', name: 'Inbox', parentId: null, icon: 'inbox', createdAt: now - 40 * DAY },
    { id: 'book-getting-started', name: 'Getting Started', parentId: null, icon: 'rocket', createdAt: now - 39 * DAY },
    { id: 'book-features', name: 'Features', parentId: 'book-getting-started', icon: 'sparkles', createdAt: now - 38 * DAY },
    { id: 'book-markdown', name: 'Markdown', parentId: 'book-getting-started', icon: 'file-text', createdAt: now - 38 * DAY },
    { id: 'book-projects', name: 'Projects', parentId: null, icon: 'folder-kanban', createdAt: now - 30 * DAY },
    { id: 'book-inkwell', name: 'Inkwell', parentId: 'book-projects', icon: 'pen-tool', createdAt: now - 30 * DAY },
    { id: 'book-journal', name: 'Journal', parentId: null, icon: 'notebook-pen', createdAt: now - 20 * DAY }
  ]

  const tags: Tag[] = [
    { id: 'tag-howto', name: 'howto', color: '#2f9e6e' },
    { id: 'tag-markdown', name: 'markdown', color: '#0f8f96' },
    { id: 'tag-reference', name: 'reference', color: '#64748b' },
    { id: 'tag-shortcuts', name: 'shortcuts', color: '#c97a16' },
    { id: 'tag-project', name: 'project', color: '#c73e9b' },
    { id: 'tag-ideas', name: 'ideas', color: '#5b6ee1' },
    { id: 'tag-reading', name: 'reading', color: '#7b52d3' }
  ]

  const welcomeBody = `**Inkwell** is your personal, offline-first Markdown notebook — a desktop app built around the same three-pane workflow as Inkdrop, with every note stored locally on this computer.

## The three panes

- **Sidebar** — notebooks (nest them as deep as you like), note statuses, tags and Trash.
- **Note list** — everything in the current view, with pinned notes on top and search at the top.
- **Editor** — Markdown with syntax highlighting, live preview, side-by-side mode and a distraction-free view.

## Try these first

- [ ] Press \`Cmd/Ctrl + N\` to create a note, then \`Cmd/Ctrl + T\` to start from a template
- [ ] Press \`Cmd/Ctrl + K\` to open **Telescope**, the fuzzy command palette
- [ ] Type \`[[\` in the editor to link another note
- [ ] Toggle preview with \`Cmd/Ctrl + E\` and side-by-side with \`Cmd/Ctrl + P\`
- [ ] Open **Preferences** (\`Cmd/Ctrl + ,\`) and try another theme

## Good to know

- Everything saves automatically to a single JSON file on this computer. **Preferences → Data** shows where it lives and can export a backup.
- Notes are Markdown at heart. Use **Export Note as Markdown** from the ••• menu to take any note elsewhere.
- Press \`Cmd/Ctrl + /\` to hide the sidebar, or \`Cmd/Ctrl + Shift + D\` for distraction-free writing.
- Want the full map of what this app can do? **Project roadmap** below, and \`PLAN.md\` next to the app source, cover everything.

> Tip: open **Markdown & Live Preview** in *Getting Started → Markdown* to see everything the preview renderer can do.
`

  const markdownBody = `Everything below is plain Markdown — switch between **Edit**, **Side-by-side** and **Preview** with \`Cmd/Ctrl + P\` or \`Cmd/Ctrl + E\`.

## Text formatting

Use **bold**, *italic*, ~~strikethrough~~, \`inline code\` and [links](https://commonmark.org/help/). You can also link another note directly: [Welcome to Inkwell](note://note-welcome), or simply write [[Keyboard Shortcuts]].

## Lists

- Bullet lists
  - nested items
  - with a second level
- and more

1. Ordered lists
2. count automatically
3. as you add lines

- [x] Task lists render as checkboxes
- [ ] Completed items are ticked
- [ ] Leaving one for later

## Code blocks

\`\`\`typescript
interface Note {
  id: string
  title: string
  tags: string[]
}

function greeting(note: Note): string {
  return \`Editing "\${note.title}"\`
}
\`\`\`

\`\`\`python
def fib(n: int) -> int:
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a
\`\`\`

## Tables

| Feature | Shortcut | Where |
| --- | :---: | --- |
| Toggle preview | \`Cmd/Ctrl + E\` | Any view |
| Side-by-side | \`Cmd/Ctrl + P\` | Editor |
| Telescope | \`Cmd/Ctrl + K\` | Everywhere |

## Quotes

> The best note is the one you actually wrote down.
>
> — a wise colleague

## Math

Inline math like $E = mc^2$ works, and so do display equations:

$$
\\int_a^b f(x)\\,dx = F(b) - F(a)
$$

## Diagrams

\`\`\`mermaid
flowchart LR
  A[Capture] --> B[Organize]
  B --> C[Write]
  C --> D[Review]
  D -->|new ideas| A
\`\`\`

## Headings keep ids

Headings automatically get anchor ids, so internal links like [jump to Math](#math) work inside preview.
`

  const shortcutsBody = `All shortcuts work on macOS with **⌘**; on Windows and Linux use **Ctrl** in its place.

## Global

| Action | Shortcut |
| --- | --- |
| New note | \`⌘ N\` |
| New notebook | \`⌘ ⇧ N\` |
| Toggle Telescope (command palette) | \`⌘ K\` |
| Preferences | \`⌘ ,\` |
| Toggle sidebar | \`⌘ /\` |
| Distraction-free mode | \`⌘ ⇧ D\` |
| Toggle light / dark theme | \`⌘ ⌥ T\` |
| All Notes / Templates / Trash | \`⌘ 1\` / \`⌘ 2\` / \`⌘ 3\` |
| Back / Forward through viewed notes | \`⌘ ←\` / \`⌘ →\` |

## Notes & search

| Action | Shortcut |
| --- | --- |
| New note | \`⌘ N\` |
| Duplicate note | \`⌘ D\` |
| Pin / unpin note | \`⌘ ⇧ P\` |
| Move note to Trash | \`⌘ ⌫\` (note list focused or palette) |
| Use template | \`⌘ T\` (empty note) |
| Copy note link | \`⌘ ⌥ L\` |
| Move to notebook… | via ••• menu or \`Telescope → b\` + \`⇧ Enter\` |
| Focus search | \`⌘ ⇧ F\` |
| Search all notes (global) | \`⌘ ⌥ ⇧ F\` |

## Editor

| Action | Shortcut |
| --- | --- |
| Toggle editor / preview | \`⌘ E\` |
| Side-by-side preview | \`⌘ P\` |
| Bold / italic / strikethrough | \`⌘ B\` / \`⌘ I\` / \`⌘ ⇧ X\` |
| Inline code / code block | \`⌘ ⇧ C\` / \`⌘ ⌥ C\` |
| Link | \`⌘ ⇧ K\` |
| Heading 1–4 | \`⌘ ⌥ 1\` … \`⌘ ⌥ 4\` |
| Bullet / numbered / task list | \`⌘ ⇧ 8\` / \`⌘ ⇧ 7\` / \`⌘ ⇧ 9\` |
| Blockquote | \`⌘ ⇧ .\` |

## Telescope

| Key | Action |
| --- | --- |
| \`>\` + Space | Search commands |
| \`b\` + Space | Search notebooks (\`⌘ Enter\` opens as workspace, \`⇧ Enter\` moves the current note) |
| \`t\` + Space | Search tags (\`⌘ Enter\` adds to search filter, \`⇧ Enter\` adds to the current note) |
| \`#\` + Space | Jump to a heading or task in the current note |
| \`h\` + Space | Switch theme |
| \`Esc\` | Clear, step back, close |

Prefer the mouse? Every action here is also in the app menu, the ••• menu, right-click menus, or Telescope.
`

  const roadmapBody = `This is the in-app copy of the build plan. \`PLAN.md\` in the project folder holds the longer reverse-engineering notes and roadmap.

## Shipped in v1

- [x] Three-pane desktop UI (sidebar · note list · editor) with native window chrome
- [x] Nested notebooks with icons and note counts, plus workspace focus mode
- [x] Tags with colors, note statuses, pinning, Trash with restore
- [x] Markdown editor with syntax highlighting, formatting toolbar and shortcuts
- [x] Preview with code highlighting, KaTeX math, Mermaid diagrams, task lists and tables
- [x] Search with qualifiers: \`book:\`, \`tag:\`, \`status:\`, \`title:\`, \`body:\`, quotes and \`-\` exclusions
- [x] Telescope fuzzy finder: commands, notebooks, tags, headings, themes
- [x] Note templates (built-in + custom)
- [x] Note links (\`[[Title]]\` picker and \`note://\` links) with back/forward history
- [x] Themes, preferences, JSON backup/restore, Markdown/HTML export, Markdown import
- [x] Multi-select with bulk move, trash, restore and delete permanently

## Next up

- [ ] Word-level fuzzy search index (SQLite FTS or MiniSearch) for very large workspaces
- [ ] WYSIWYG "live preview" mode in the editor
- [ ] Full customizable keymap editor (rebind any command per context)
- [ ] User stylesheet (\`styles.css\`) and plugin API
- [ ] Image paste and local attachment storage

## Later

- [ ] End-to-end encrypted sync between devices
- [ ] Mobile companion app
- [ ] Local HTTP API + MCP server for AI agents
- [ ] Web clipper and importers (Notion, Evernote, Bear)
- [ ] Revision history
`

  const readingBody = `**Source:** *Thinking in Systems* — Donella Meadows  
**Tags:** systems, mental models

## Big idea

A system is more than a collection of parts: it is the set of relationships between them, and the stock–flow structure often explains behavior better than any single event does.

## Notes

- Events sit on top of patterns, which sit on top of structure. Most arguments happen at the event level.
- A stock is a memory of the history of flows. You can only change a stock through its flows.
- Leverage points are counterintuitive: parameters are usually weak, while rules, information flows and goals are strong.
- "Bounded rationality" — everyone makes the best decision they can with the information they have at the time.

## Quotes

> We can't control systems, but we can dance with them.

## How I will use this

- When debugging a process, draw the stock and the flows before proposing fixes.
- Look for delays and feedback loops in my own habits, not just willpower.
`

  const inboxBody = `A parking lot for things that need a home. When this note gets long, split it into real notes and file them.

- Try a weekly review every Friday — the template is in **Custom** templates
- Bookmark: the [Markdown guide](https://www.markdownguide.org/)
`

  const customTemplateBody = `**Date:** {{date}}  
**With:** 

## Since we last talked

- 

## Feedback

- 

## Growth & goals

- [ ] 

## Follow-ups

- [ ] 
`

  const archivedBody = `This draft was abandoned after the first sketch. It lives in Trash to show how restore and delete-forever work.

## Sketch

An idea for a CLI that turns meeting notes into action items... 

- [ ] Revisit someday
`

  const notes: Note[] = [
    {
      id: 'note-welcome',
      title: 'Welcome to Inkwell',
      body: welcomeBody,
      bookId: 'book-getting-started',
      tags: ['tag-howto'],
      status: 'active',
      pinned: true,
      createdAt: now - 12 * DAY,
      updatedAt: now - 8 * MIN,
      deletedAt: null
    },
    {
      id: 'note-markdown-demo',
      title: 'Markdown & Live Preview',
      body: markdownBody,
      bookId: 'book-markdown',
      tags: ['tag-markdown', 'tag-reference'],
      status: 'completed',
      pinned: true,
      createdAt: now - 11 * DAY,
      updatedAt: now - 3 * HOUR,
      deletedAt: null
    },
    {
      id: 'note-shortcuts',
      title: 'Keyboard Shortcuts',
      body: shortcutsBody,
      bookId: 'book-features',
      tags: ['tag-shortcuts', 'tag-reference'],
      status: 'completed',
      pinned: false,
      createdAt: now - 10 * DAY,
      updatedAt: now - 26 * HOUR,
      deletedAt: null
    },
    {
      id: 'note-roadmap',
      title: 'Inkwell — Personal Roadmap',
      body: roadmapBody,
      bookId: 'book-inkwell',
      tags: ['tag-project', 'tag-ideas'],
      status: 'active',
      pinned: false,
      createdAt: now - 9 * DAY,
      updatedAt: now - 2 * DAY,
      deletedAt: null
    },
    {
      id: 'note-reading',
      title: 'Reading notes — Thinking in Systems',
      body: readingBody,
      bookId: 'book-journal',
      tags: ['tag-reading', 'tag-ideas'],
      status: 'onHold',
      pinned: false,
      createdAt: now - 6 * DAY,
      updatedAt: now - 4 * DAY,
      deletedAt: null
    },
    {
      id: 'note-inbox',
      title: 'Capture ideas here',
      body: inboxBody,
      bookId: 'book-inbox',
      tags: ['tag-ideas'],
      status: 'none',
      pinned: false,
      createdAt: now - 5 * DAY,
      updatedAt: now - 5 * DAY,
      deletedAt: null
    },
    {
      id: 'note-custom-template',
      title: 'One-on-one',
      body: customTemplateBody,
      bookId: 'book-inbox',
      tags: ['tag-howto'],
      status: 'none',
      pinned: false,
      createdAt: now - 4 * DAY,
      updatedAt: now - 4 * DAY,
      deletedAt: null,
      isTemplate: true
    },
    {
      id: 'note-old-draft',
      title: 'Old draft — abandoned idea',
      body: archivedBody,
      bookId: 'book-inkwell',
      tags: [],
      status: 'dropped',
      pinned: false,
      createdAt: now - 15 * DAY,
      updatedAt: now - 3 * DAY,
      deletedAt: now - 2 * DAY,
      trashedFromBookId: 'book-inkwell'
    }
  ]

  const settings: Settings = { ...defaultSettings(), lastNoteId: 'note-welcome' }

  return { notebooks, tags, notes, settings }
}

/** Notebooks that must always exist. */
export const INBOX_ID = 'book-inbox'
