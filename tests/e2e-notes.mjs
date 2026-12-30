import { createRequire } from 'module'
import { mkdirSync, rmSync, existsSync, readFileSync } from 'fs'
import { tmpdir } from 'os'
import { dirname, join } from 'path'
import { fileURLToPath } from 'url'

const PROJECT = dirname(dirname(fileURLToPath(import.meta.url)))
const require = createRequire(join(PROJECT, 'package.json'))
const { _electron: electron } = require('playwright-core')

const BASE = process.env.E2E_BASE || join(tmpdir(), 'inkwell-e2e')
const SHOTS = join(BASE, 'shots-notes')
mkdirSync(SHOTS, { recursive: true })
const DATA = join(BASE, 'e2e2-data')
rmSync(DATA, { recursive: true, force: true })
mkdirSync(DATA, { recursive: true })

const results = []
const pageErrors = []
const consoleErrors = []

const app = await electron.launch({
  args: ['.'],
  cwd: PROJECT,
  env: { ...process.env, INKWELL_USER_DATA: DATA, NODE_ENV: 'production' }
})
const page = await app.firstWindow()
page.setDefaultTimeout(8000)
page.on('pageerror', (err) => pageErrors.push(err.message))
page.on('console', (msg) => {
  if (msg.type() === 'error') consoleErrors.push(msg.text())
  if (msg.type() === 'warning' && !msg.text().includes('Security Warning')) consoleErrors.push('WARN: ' + msg.text())
})

await page.waitForSelector('.app', { timeout: 20000 })
await page.waitForTimeout(800)

const shot = async (name) => page.screenshot({ path: join(SHOTS, name + '.png') })
const wait = (ms) => page.waitForTimeout(ms)

async function step(name, fn) {
  try {
    const info = await fn()
    results.push({ name, ok: true })
    console.log('PASS', name, info !== undefined ? JSON.stringify(info) : '')
  } catch (err) {
    results.push({ name, ok: false, error: String(err.message || err).split('\n')[0] })
    console.log('FAIL', name, '—', String(err.message || err).split('\n')[0])
    await shot('FAIL-' + name.replace(/[^a-z0-9]+/gi, '-').slice(0, 60)).catch(() => {})
  }
}

// Helpers -------------------------------------------------------------------
const closeOverlays = async () => {
  for (let i = 0; i < 5; i++) {
    const open = await page.evaluate(
      () => !!document.querySelector('.palette, .picker-card, .link-picker, .menu, .modal-card')
    )
    if (!open) return
    await page.keyboard.press('Escape')
    await wait(160)
  }
}

const openPalette = async (prefix) => {
  await closeOverlays()
  await page.keyboard.press('Meta+k')
  await page.waitForSelector('.palette')
  await wait(200)
  if (prefix) {
    await page.keyboard.type(prefix)
    await page.keyboard.press('Space')
    await wait(200)
  }
}

const goAllNotes = async () => {
  await closeOverlays()
  await page.keyboard.press('Meta+Digit1')
  await wait(300)
}

const status = async () =>
  page.evaluate(() => ({
    listTitle: document.querySelector('.list-title')?.textContent ?? null,
    activeSide: document.querySelector('.side-row.is-active')?.querySelector('.side-row-label')?.textContent ?? document.querySelector('.side-row.is-active')?.textContent ?? null,
    noteTitle: document.querySelector('.editor-title-input')?.value ?? null,
    noteCount: document.querySelectorAll('.note-item').length,
    notes: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent),
    theme: document.documentElement.dataset.theme,
    appearance: document.documentElement.dataset.appearance,
    mode: [...document.querySelectorAll('.segmented button')].findIndex((b) => b.classList.contains('is-active')),
    toast: document.querySelector('.toast')?.textContent ?? null
  }))

// ===========================================================================
// 1. Structure
// ===========================================================================
await step('initial structure', async () => {
  const info = await page.evaluate(() => ({
    notebooks: [...document.querySelectorAll('.side-row.book-row')].map((e) => ({
      label: e.querySelector('.side-row-label')?.textContent,
      pad: e.style.paddingLeft,
      count: e.querySelector('.side-row-count')?.textContent
    })),
    statuses: [...document.querySelectorAll('.tags-group')].length,
    noteItems: document.querySelectorAll('.note-item').length,
    pinned: document.querySelectorAll('.note-item .note-pin').length,
    activeTitle: document.querySelector('.editor-title-input')?.value,
    appClass: document.querySelector('.app')?.className
  }))
  return info
})

// ===========================================================================
// 2. Preview links + history
// ===========================================================================
await step('preview note link opens target and history back/forward works', async () => {
  await page.locator('.note-item', { hasText: 'Markdown & Live Preview' }).click()
  await wait(350)
  await page.locator('.segmented button').nth(2).click()
  await wait(1500)
  await page.locator('.markdown-body a.note-link').first().click()
  await wait(600)
  const afterLink = await page.locator('.editor-title-input').inputValue()
  await page.keyboard.press('Meta+ArrowLeft')
  await wait(500)
  const afterBack = await page.locator('.editor-title-input').inputValue()
  await page.keyboard.press('Meta+ArrowRight')
  await wait(500)
  const afterFwd = await page.locator('.editor-title-input').inputValue()
  await page.keyboard.press('Meta+ArrowLeft')
  await wait(400)
  // Back to edit mode
  await page.locator('.segmented button').nth(0).click()
  await wait(400)
  if (afterLink !== 'Welcome to Inkwell') throw new Error('note link did not open Welcome: ' + afterLink)
  if (afterBack !== 'Markdown & Live Preview') throw new Error('back failed: ' + afterBack)
  if (afterFwd !== 'Welcome to Inkwell') throw new Error('forward failed: ' + afterFwd)
  return { afterLink, afterBack, afterFwd }
})

// ===========================================================================
// 3. Telescope: commands → template picker
// ===========================================================================
await step('palette home lists 5 sources with counts', async () => {
  await openPalette()
  const info = await page.evaluate(() => ({
    sources: [...document.querySelectorAll('.palette-item.is-source')].map((e) => ({
      key: e.querySelector('.palette-key-badge')?.textContent,
      title: e.querySelector('.palette-item-title')?.textContent,
      count: e.querySelector('.palette-kind')?.textContent
    })),
    footer: document.querySelector('.palette-footer')?.textContent
  }))
  if (info.sources.length !== 5) throw new Error('expected 5 sources, got ' + info.sources.length)
  return info
})

await step('palette "> " scopes to commands; run Use Template… → picker opens with warning', async () => {
  await page.keyboard.type('>')
  await page.keyboard.press('Space')
  await wait(250)
  const scoped = await page.evaluate(() => ({
    prefix: document.querySelector('.palette-prefix')?.textContent,
    placeholder: document.querySelector('.palette-input')?.getAttribute('placeholder'),
    scopeLabel: document.querySelector('.palette-scope-label')?.textContent,
    count: document.querySelectorAll('.palette-item').length,
    first: document.querySelector('.palette-item .palette-item-title')?.textContent
  }))
  await shot('b-01-palette-commands')
  await page.keyboard.type('use template')
  await wait(350)
  const filtered = await page.evaluate(() => [...document.querySelectorAll('.palette-item .palette-item-title')].map((e) => e.textContent))
  await page.keyboard.press('Enter')
  await page.waitForSelector('.picker-card')
  await wait(500)
  const picker = await page.evaluate(() => ({
    open: !!document.querySelector('.picker-card'),
    paletteGone: !document.querySelector('.palette'),
    warning: document.querySelector('.picker-warning')?.textContent ?? null,
    groups: [...document.querySelectorAll('.picker-group-label')].map((e) => e.textContent),
    items: document.querySelectorAll('.picker-item').length,
    actions: [...document.querySelectorAll('.picker-actions .btn')].map((e) => e.textContent?.trim()),
    previewTitle: document.querySelector('.picker-preview-title')?.textContent
  }))
  await shot('b-02-template-picker')
  if (!picker.warning) throw new Error('expected warning for non-empty target note')
  return { scoped, filtered: filtered.slice(0, 5), picker }
})

await step('template picker filters by search and creates new note from template', async () => {
  const before = await page.locator('.note-item').count()
  await page.locator('.picker-search-input').fill('bug')
  await wait(400)
  const names = await page.evaluate(() => [...document.querySelectorAll('.picker-item-name')].map((e) => e.textContent))
  await page.locator('.picker-item', { hasText: 'Bug report' }).first().click()
  await wait(400)
  const previewTitle = await page.locator('.picker-preview-title').textContent()
  await shot('b-03-picker-filtered')
  if (previewTitle !== 'Bug report') throw new Error('picker selection wrong: ' + previewTitle)
  await page.locator('.picker-actions .btn.primary').click()
  await wait(900)
  const after = await page.evaluate(() => ({
    pickerGone: !document.querySelector('.picker-card'),
    title: document.querySelector('.editor-title-input')?.value,
    selectedListItem: document.querySelector('.note-item.is-selected .note-item-title')?.textContent,
    count: document.querySelectorAll('.note-item').length,
    bodyStart: (document.querySelector('.cm-content')?.textContent ?? '').slice(0, 60),
    tags: [...document.querySelectorAll('.editor-meta-row .tag-chip-label')].map((e) => e.textContent),
    statusLabel: document.querySelector('.editor-meta-row .meta-btn[title="Set status"]')?.textContent?.trim() ?? null
  }))
  await shot('b-04-created-from-template')
  if (!after.pickerGone) throw new Error('picker did not close')
  if (after.count !== before + 1) throw new Error(`note count expected ${before + 1}, got ${after.count}`)
  if (after.title !== 'Bug —') throw new Error('unexpected new note title: ' + JSON.stringify(after.title))
  if (!after.tags.includes('bug')) throw new Error('template tag missing: ' + JSON.stringify(after.tags))
  if (after.statusLabel !== 'Active') throw new Error('template status missing: ' + JSON.stringify(after.statusLabel))
  return { names, previewTitle, before, after }
})

await step('trash the template-created note via its context menu', async () => {
  await page.locator('.note-item.is-selected').click({ button: 'right' })
  await page.waitForSelector('.menu')
  await page.locator('.menu-item', { hasText: 'Move to Trash' }).click()
  await wait(500)
  return await status()
})

// ===========================================================================
// 4. Telescope: themes
// ===========================================================================
await step('palette "h " scopes to themes, applies Nord then Paper then Midnight', async () => {
  await openPalette()
  await page.keyboard.type('h')
  await page.keyboard.press('Space')
  await wait(300)
  const scoped = await page.evaluate(() => ({
    prefix: document.querySelector('.palette-prefix')?.textContent,
    placeholder: document.querySelector('.palette-input')?.getAttribute('placeholder'),
    items: [...document.querySelectorAll('.palette-item')].map((e) => ({
      title: e.querySelector('.palette-item-title')?.textContent,
      current: [...e.querySelectorAll('.palette-kind')].map((k) => k.textContent).join(','),
      swatch: !!e.querySelector('.theme-swatch')
    }))
  }))
  await shot('b-05-palette-themes')

  await page.keyboard.type('nord')
  await wait(300)
  await page.keyboard.press('Enter')
  await wait(500)
  const nord = await page.evaluate(() => ({ theme: document.documentElement.dataset.theme, appearance: document.documentElement.dataset.appearance, toast: document.querySelector('.toast')?.textContent }))
  await shot('b-06-theme-nord')

  await openPalette('h')
  await page.keyboard.type('paper')
  await wait(300)
  await page.keyboard.press('Enter')
  await wait(700)
  const paper = await page.evaluate(() => ({ theme: document.documentElement.dataset.theme, appearance: document.documentElement.dataset.appearance }))
  await shot('b-07-theme-paper')

  // Toggle appearance shortcut should now go to dark, then back to light
  await page.keyboard.press('Alt+Meta+KeyT')
  await wait(500)
  const toggled1 = await page.evaluate(() => ({ theme: document.documentElement.dataset.theme, appearance: document.documentElement.dataset.appearance }))
  await page.keyboard.press('Alt+Meta+KeyT')
  await wait(500)
  const toggled2 = await page.evaluate(() => ({ theme: document.documentElement.dataset.theme, appearance: document.documentElement.dataset.appearance }))

  await openPalette('h')
  await page.keyboard.type('midnight')
  await wait(300)
  await page.keyboard.press('Enter')
  await wait(500)
  const midnight = await page.evaluate(() => ({ theme: document.documentElement.dataset.theme, appearance: document.documentElement.dataset.appearance }))

  if (nord.theme !== 'nord') throw new Error('nord not applied: ' + JSON.stringify(nord))
  if (paper.theme !== 'paper' || paper.appearance !== 'light') throw new Error('paper not applied: ' + JSON.stringify(paper))
  if (toggled1.appearance !== 'dark' || toggled2.theme !== 'paper') throw new Error('appearance toggle failed: ' + JSON.stringify({ toggled1, toggled2 }))
  if (midnight.theme !== 'midnight') throw new Error('midnight not applied: ' + JSON.stringify(midnight))
  return { scopedCount: scoped.items.length, scoped: { prefix: scoped.prefix, placeholder: scoped.placeholder }, current: scoped.items.filter((i) => i.current.includes('current')).map((i) => i.title), nord, paper, toggled1, toggled2, midnight }
})

// ===========================================================================
// 5. Telescope: notebooks
// ===========================================================================
await step('palette "b " scopes to notebooks, opens notebook Markdown, then Cmd+1 back', async () => {
  await openPalette('b')
  await wait(250)
  const scoped = await page.evaluate(() => ({
    prefix: document.querySelector('.palette-prefix')?.textContent,
    placeholder: document.querySelector('.palette-input')?.getAttribute('placeholder'),
    items: [...document.querySelectorAll('.palette-item')].slice(0, 10).map((e) => ({
      title: e.querySelector('.palette-item-title')?.textContent,
      sub: e.querySelector('.palette-item-sub')?.textContent
    })),
    footer: document.querySelector('.palette-footer')?.textContent
  }))
  await shot('b-08-palette-notebooks')
  await page.keyboard.type('markdown')
  await wait(300)
  await page.keyboard.press('Enter')
  await wait(500)
  const opened = await status()
  await shot('b-09-notebook-view')
  await page.keyboard.press('Meta+Digit1')
  await wait(400)
  const back = await status()
  if (opened.listTitle !== 'Markdown') throw new Error('notebook view not opened: ' + JSON.stringify(opened))
  return { scoped, opened: { listTitle: opened.listTitle, notes: opened.notes }, back: back.listTitle }
})

// ===========================================================================
// 6. Telescope: tags
// ===========================================================================
await step('palette "t " scopes to tags, opens howto tag view, Cmd+1 back', async () => {
  await openPalette('t')
  await wait(250)
  const scoped = await page.evaluate(() => ({
    prefix: document.querySelector('.palette-prefix')?.textContent,
    placeholder: document.querySelector('.palette-input')?.getAttribute('placeholder'),
    items: [...document.querySelectorAll('.palette-item')].slice(0, 8).map((e) => e.querySelector('.palette-item-title')?.textContent)
  }))
  await page.keyboard.type('howto')
  await wait(300)
  await page.keyboard.press('Enter')
  await wait(500)
  const opened = await status()
  await shot('b-10-tag-view')
  await page.keyboard.press('Meta+Digit1')
  await wait(400)
  if (opened.listTitle !== '#howto') throw new Error('tag view not opened: ' + JSON.stringify(opened))
  return { scoped, opened: { listTitle: opened.listTitle, notes: opened.notes } }
})

// ===========================================================================
// 7. Telescope: TOC
// ===========================================================================
await step('palette "# " lists headings/tasks and jumps to a heading', async () => {
  await page.locator('.note-item', { hasText: 'Markdown & Live Preview' }).click()
  await wait(350)
  await page.locator('.segmented button').nth(0).click()
  await wait(300)
  await page.locator('.cm-content').click()
  await wait(200)
  await openPalette('#')
  await wait(300)
  const scoped = await page.evaluate(() => ({
    prefix: document.querySelector('.palette-prefix')?.textContent,
    placeholder: document.querySelector('.palette-input')?.getAttribute('placeholder'),
    items: [...document.querySelectorAll('.palette-item')].map((e) => ({
      title: e.querySelector('.palette-item-title')?.textContent,
      sub: e.querySelector('.palette-item-sub')?.textContent,
      kind: e.querySelector('.palette-kind')?.textContent
    }))
  }))
  await shot('b-11-palette-toc')
  await page.keyboard.type('tables')
  await wait(300)
  await page.keyboard.press('Enter')
  await wait(600)
  const after = await page.evaluate(() => ({
    paletteGone: !document.querySelector('.palette'),
    status: document.querySelector('.editor-status')?.textContent,
    activeLine: document.querySelector('.cm-activeLine')?.textContent
  }))
  if (!after.paletteGone) throw new Error('palette did not close after TOC jump')
  if (!/Ln (44|45|46)/.test(after.status || '')) throw new Error('cursor did not jump, status=' + after.status)
  return { count: scoped.items.length, first: scoped.items.slice(0, 4), scoped: { prefix: scoped.prefix, placeholder: scoped.placeholder }, after }
})

await step('palette plain query mixes sources with kind labels', async () => {
  await openPalette()
  await page.keyboard.type('table')
  await wait(400)
  const info = await page.evaluate(() => ({
    sections: [...document.querySelectorAll('.palette-section')].map((e) => e.textContent),
    kinds: [...document.querySelectorAll('.palette-kind')].map((e) => e.textContent).slice(0, 12),
    first: [...document.querySelectorAll('.palette-item-title')].slice(0, 5).map((e) => e.textContent),
    hits: document.querySelectorAll('.palette-item .fuzzy-hit').length
  }))
  await shot('b-12-palette-mixed')
  await page.keyboard.press('Escape')
  await wait(250)
  const afterFirstEsc = await page.evaluate(() => ({
    open: !!document.querySelector('.palette'),
    query: document.querySelector('.palette-input')?.value ?? null,
    items: document.querySelectorAll('.palette-item').length
  }))
  await page.keyboard.press('Escape')
  await wait(250)
  const closed = await page.evaluate(() => !document.querySelector('.palette'))
  if (!afterFirstEsc.open) throw new Error('first Escape should clear query but keep palette open')
  if (afterFirstEsc.query !== '') throw new Error('first Escape did not clear query: ' + JSON.stringify(afterFirstEsc))
  if (!closed) throw new Error('second Escape should close palette')
  return { ...info, afterFirstEsc, closed }
})

// ===========================================================================
// 8. Search qualifiers
// ===========================================================================
await step('search qualifiers + highlighting', async () => {
  const search = page.locator('.list-search-input')
  const out = {}
  for (const q of [
    'tag:reference',
    'book:markdown',
    'book:"Getting Started"',
    'book:projects',
    'status:active',
    'tag:reference -tag:shortcuts',
    '"side-by-side"',
    'title:roadmap',
    'body:mermaid',
    '-tag:reference'
  ]) {
    await search.fill(q)
    await wait(280)
    out[q] = {
      n: await page.locator('.note-item').count(),
      first: await page.locator('.note-item-title').first().textContent().catch(() => null)
    }
  }
  await search.fill('mermaid')
  await wait(350)
  const marks = await page.evaluate(() => ({
    hits: [...document.querySelectorAll('.search-hit')].map((e) => e.textContent),
    scopeChip: document.querySelector('.scope-chip')?.textContent ?? null,
    hints: document.querySelector('.search-hints')?.textContent ?? null
  }))
  await shot('b-13-search-mermaid')
  // qualifier suggestion chips appear while typing free words, then hide once a qualifier is present
  await search.fill('syntax')
  await wait(350)
  const chips = await page.evaluate(() => [...document.querySelectorAll('.qualifier-chip')].map((e) => e.textContent))
  await shot('b-14-search-qualifier-hints')
  if (chips.length !== 5) throw new Error('expected 5 qualifier chips, got ' + JSON.stringify(chips))
  await page.locator('.qualifier-chip', { hasText: 'status:' }).click()
  await wait(300)
  const appended = await page.evaluate(() => ({
    value: document.querySelector('.list-search-input')?.value ?? null,
    chips: document.querySelectorAll('.qualifier-chip').length
  }))
  if (appended.value !== 'syntax status:') throw new Error('chip did not append qualifier: ' + JSON.stringify(appended))
  if (appended.chips !== 0) throw new Error('chips should hide once a qualifier is present: ' + JSON.stringify(appended))
  await search.fill('status:active')
  await wait(300)
  const afterChip = await page.locator('.note-item').count()
  if (afterChip !== 2) throw new Error('status:active count after chip: ' + afterChip)
  await search.fill('')
  await wait(300)
  const expect = {
    'tag:reference': 2,
    'book:markdown': 1,
    'book:"Getting Started"': 3,
    'book:projects': 1,
    'status:active': 2,
    'tag:reference -tag:shortcuts': 1,
    '"side-by-side"': 3,
    'title:roadmap': 1,
    'body:mermaid': 2,
    '-tag:reference': 0
  }
  for (const [q, n] of Object.entries(expect)) {
    if (out[q].n !== n) throw new Error(`query "${q}" expected ${n}, got ${out[q].n}`)
  }
  return { counts: Object.fromEntries(Object.entries(out).map(([k, v]) => [k, v.n])), marks, chips, appended }
})

// ===========================================================================
// 9. Scope chip: view-scoped search + global toggle
// ===========================================================================
await step('scope chip switches from view to global search', async () => {
  await page.locator('.side-row.book-row', { hasText: 'Markdown' }).click()
  await wait(400)
  const search = page.locator('.list-search-input')
  await search.fill('mermaid')
  await wait(400)
  const before = await page.evaluate(() => ({
    scope: document.querySelector('.scope-chip')?.textContent ?? null,
    scopeGlobal: document.querySelector('.scope-chip')?.classList.contains('is-global') ?? false,
    n: document.querySelectorAll('.note-item').length
  }))
  await page.locator('.scope-chip').click()
  await wait(400)
  const after = await page.evaluate(() => ({
    scope: document.querySelector('.scope-chip')?.textContent ?? null,
    scopeGlobal: document.querySelector('.scope-chip')?.classList.contains('is-global') ?? false,
    n: document.querySelectorAll('.note-item').length
  }))
  if (before.scope !== 'Markdown') throw new Error('scope chip not view-scoped: ' + JSON.stringify(before))
  if (after.scope !== 'All notes' || !after.scopeGlobal) throw new Error('scope did not go global: ' + JSON.stringify(after))
  if (after.n !== 2) throw new Error('global search count: ' + after.n)
  await page.locator('.side-row.book-row', { hasText: 'Journal' }).click()
  await wait(400)
  await search.fill('')
  await wait(300)
  return { before, after }
})

// ===========================================================================
// 10. New note + markdown preview + tasks + split
// ===========================================================================
await step('create note via Cmd+N in All Notes, type title + body', async () => {
  await goAllNotes()
  await page.keyboard.press('Meta+KeyN')
  await wait(500)
  const focused = await page.evaluate(() => document.activeElement?.id)
  await page.keyboard.type('Meeting Notes E2E')
  await wait(150)
  const body = [
    '# Weekly sync',
    '',
    'Paragraph with **bold**, *italic* and `inline code`.',
    '',
    '- [ ] alpha',
    '- [x] beta',
    '- [ ] gamma',
    '',
    '| Item | Owner |',
    '| --- | --- |',
    '| Spec | Ada |',
    '| Build | Lin |',
    '',
    '> Ship small, ship often.',
    '',
    '```ts',
    'const sum = (a: number, b: number) => a + b',
    'console.log(sum(1, 2))',
    '```',
    '',
    'Inline $e^{i\\pi} + 1 = 0$ and block:',
    '',
    '$$',
    '\\sum_{k=1}^{n} k = \\frac{n(n+1)}{2}',
    '$$',
    '',
    '```mermaid',
    'graph LR',
    '  Idea --> Build --> Ship',
    '```',
    ''
  ].join('\n')
  await page.locator('.cm-content').click()
  await page.keyboard.insertText(body)
  await wait(500)
  const info = await page.evaluate(() => ({
    title: document.querySelector('.editor-title-input')?.value,
    listTitle: document.querySelector('.list-title')?.textContent,
    selectedCard: document.querySelector('.note-item.is-selected .note-item-title')?.textContent,
    lines: document.querySelectorAll('.cm-line').length,
    focusedTitle: document.activeElement?.id
  }))
  await shot('b-15-new-note-edit')
  if (info.listTitle !== 'All Notes') throw new Error('view changed after new note: ' + info.listTitle)
  return { focusedAtCreate: focused, info }
})

await step('preview of new note: KaTeX, Mermaid, highlight.js, tasks, tables; toggle a task', async () => {
  await page.locator('.segmented button').nth(2).click()
  await wait(2000)
  const stats = await page.evaluate(() => ({
    h1: document.querySelector('.markdown-body h1')?.textContent,
    tasks: document.querySelectorAll('.markdown-body .task-list-item-checkbox').length,
    checked: document.querySelectorAll('.markdown-body .task-list-item-checkbox:checked').length,
    table: document.querySelectorAll('.markdown-body table').length,
    codeBlocks: document.querySelectorAll('.markdown-body .code-block').length,
    hljs: document.querySelectorAll('.markdown-body .code-block .hljs span').length,
    katex: document.querySelectorAll('.markdown-body .katex').length,
    katexDisplay: document.querySelectorAll('.markdown-body .katex-display').length,
    mermaidSvg: document.querySelectorAll('.mermaid-block.is-rendered svg').length,
    mermaidErr: document.querySelectorAll('.mermaid-block.is-error').length,
    copyBtns: document.querySelectorAll('.code-copy-btn').length
  }))
  await shot('b-16-new-note-preview')
  await page.locator('.markdown-body-wrap').evaluate((el) => (el.scrollTop = el.scrollHeight))
  await wait(350)
  await shot('b-17-new-note-preview-bottom')
  // toggle gamma (index 2)
  await page.locator('.markdown-body .task-list-item-checkbox').nth(2).click({ force: true })
  await wait(400)
  // back to edit to confirm source changed
  await page.locator('.segmented button').nth(0).click()
  await wait(450)
  const sourceHasGamma = await page.evaluate(() => (document.querySelector('.cm-content')?.textContent ?? '').includes('- [x] gamma'))
  if (!sourceHasGamma) throw new Error('task toggle did not update source')
  // split via shortcut Meta+P
  await page.keyboard.press('Meta+KeyP')
  await wait(900)
  const split = await page.evaluate(() => ({
    isSplit: !!document.querySelector('.editor-content.is-split'),
    hasEditor: !!document.querySelector('.editor-content.is-split .cm-editor'),
    hasPreview: !!document.querySelector('.editor-content.is-split .markdown-body')
  }))
  await shot('b-18-split')
  await page.locator('.segmented button').nth(0).click()
  await wait(350)
  if (stats.katex < 2 || stats.mermaidSvg !== 1 || stats.codeBlocks !== 1 || stats.hljs === 0 || stats.tasks !== 3) {
    throw new Error('preview stats unexpected: ' + JSON.stringify(stats))
  }
  if (!split.isSplit) throw new Error('Meta+P did not enter split mode')
  return { stats, sourceHasGamma, split }
})

// ===========================================================================
// 11. Tag editor, status menu, notebook menu
// ===========================================================================
await step('tag popover creates a colored tag and adds an existing tag', async () => {
  await page.locator('.tag-add-btn').click()
  await page.waitForSelector('.tag-popover')
  await page.keyboard.type('e2e-tag')
  await wait(350)
  const pop = await page.evaluate(() => ({
    create: document.querySelector('.tag-popover-item.is-create')?.textContent,
    swatches: document.querySelectorAll('.color-dot-btn').length
  }))
  await shot('b-19-tag-popover')
  await page.locator('.color-dot-btn').nth(5).click()
  await wait(450)
  const afterCreate = await page.evaluate(() => ({
    chips: [...document.querySelectorAll('.editor-meta-row .tag-chip')].map((e) => ({ name: e.querySelector('.tag-chip-label')?.textContent, color: e.style.background })),
    sidebarTag: [...document.querySelectorAll('.tag-row')].find((e) => e.textContent?.includes('e2e-tag'))?.textContent ?? null
  }))
  // add existing tag howto
  await page.locator('.tag-add-btn').click()
  await page.waitForSelector('.tag-popover')
  await page.keyboard.type('howto')
  await wait(250)
  await page.keyboard.press('Enter')
  await wait(400)
  const chips = await page.evaluate(() => [...document.querySelectorAll('.editor-meta-row .tag-chip-label')].map((e) => e.textContent))
  await shot('b-20-tags-added')
  if (!chips.includes('e2e-tag') || !chips.includes('howto')) throw new Error('tags missing: ' + JSON.stringify(chips))
  return { pop, afterCreate, chips }
})

await step('status menu sets Active; notebook menu moves note to Inbox', async () => {
  // status
  await page.locator('.editor-meta-row .meta-btn').filter({ hasText: /No status|Active/ }).first().click()
  await page.waitForSelector('.menu')
  const statusItems = await page.evaluate(() => [...document.querySelectorAll('.menu-item-label')].map((e) => e.textContent))
  await page.locator('.menu-item', { hasText: 'Active' }).click()
  await wait(350)
  const afterStatus = await page.evaluate(() => ({
    meta: document.querySelector('.editor-meta-row')?.textContent,
    listDot: !!document.querySelector('.note-item.is-selected .status-dot')
  }))
  // notebook
  await page.locator('.editor-meta-row .meta-btn').filter({ hasText: /Getting Started|Inbox|Markdown|Journal|Inkwell/ }).first().click()
  await page.waitForSelector('.menu')
  const bookItems = await page.evaluate(() => [...document.querySelectorAll('.menu-item-label')].map((e) => e.textContent))
  await shot('b-21-notebook-menu')
  await page.locator('.menu-item', { hasText: /^Inbox$/ }).click()
  await wait(400)
  const afterBook = await page.evaluate(() => ({
    meta: document.querySelector('.editor-meta-row .meta-btn')?.textContent,
    activeCount: [...document.querySelectorAll('.side-row')].find((e) => e.textContent?.includes('Active'))?.querySelector('.side-row-count')?.textContent
  }))
  if (!statusItems.includes('On Hold')) throw new Error('status menu incomplete')
  if (!afterStatus.meta?.includes('Active')) throw new Error('status not set: ' + afterStatus.meta)
  if (!afterBook.meta?.includes('Inbox')) throw new Error('notebook not changed: ' + JSON.stringify(afterBook))
  return { statusItems, bookItems: bookItems.slice(0, 10), afterStatus, afterBook }
})

// ===========================================================================
// 12. Notebook + tag dialogs
// ===========================================================================
await step('create notebook, sub-notebook, rename and delete', async () => {
  await page.locator('.side-mini-btn[title="New notebook"]').click()
  await page.waitForSelector('.modal-card')
  await page.keyboard.type('Research')
  await wait(200)
  await shot('b-22-new-notebook-dialog')
  const dlg = await page.evaluate(() => ({
    title: document.querySelector('.modal-title')?.textContent,
    fields: document.querySelectorAll('.icon-choice').length,
    submit: document.querySelector('.modal-foot .btn.primary, .modal-foot .btn.danger-solid')?.textContent?.trim()
  }))
  await page.locator('.icon-choice').nth(4).click()
  await page.locator('.modal-foot .btn.primary').click()
  await wait(500)
  const created = await page.evaluate(() => [...document.querySelectorAll('.side-row.book-row .side-row-label')].map((e) => e.textContent))
  if (!created.includes('Research')) throw new Error('notebook not created: ' + JSON.stringify(created))

  // sub notebook via context menu
  await page.locator('.side-row.book-row', { hasText: 'Research' }).click({ button: 'right' })
  await page.waitForSelector('.menu')
  const nbMenu = await page.evaluate(() => [...document.querySelectorAll('.menu-item-label')].map((e) => e.textContent))
  await page.locator('.menu-item', { hasText: 'New Sub-notebook' }).click()
  await page.waitForSelector('.modal-card')
  await page.keyboard.type('Papers')
  await page.locator('.modal-foot .btn.primary').click()
  await wait(500)
  const pads = await page.evaluate(() =>
    [...document.querySelectorAll('.side-row.book-row')]
      .filter((e) => ['Research', 'Papers'].includes(e.querySelector('.side-row-label')?.textContent ?? ''))
      .map((e) => ({ name: e.querySelector('.side-row-label')?.textContent, pad: e.style.paddingLeft }))
  )

  // rename Papers
  await page.locator('.side-row.book-row', { hasText: 'Papers' }).click({ button: 'right' })
  await page.waitForSelector('.menu')
  await page.locator('.menu-item', { hasText: 'Rename' }).click()
  await page.waitForSelector('.modal-card')
  await page.locator('.modal-card .text-input').fill('Papers & Essays')
  await page.locator('.modal-foot .btn.primary').click()
  await wait(450)
  const renamed = await page.evaluate(() => [...document.querySelectorAll('.side-row.book-row .side-row-label')].map((e) => e.textContent))
  if (!renamed.includes('Papers & Essays')) throw new Error('rename failed')

  // delete Papers & Essays
  await page.locator('.side-row.book-row', { hasText: 'Papers & Essays' }).click({ button: 'right' })
  await page.waitForSelector('.menu')
  await page.locator('.menu-item', { hasText: /Delete/ }).click()
  await page.waitForSelector('.modal-card')
  const delTitle = await page.locator('.modal-title').textContent()
  await page.locator('.modal-foot .btn.primary, .modal-foot .btn.danger-solid, .modal-foot .btn.danger').last().click()
  await wait(500)
  const afterDelete = await page.evaluate(() => [...document.querySelectorAll('.side-row.book-row .side-row-label')].map((e) => e.textContent))
  if (afterDelete.includes('Papers & Essays')) throw new Error('delete failed')
  return { dlg, nbMenu, pads, renamed: renamed.slice(-4), delTitle, hasResearch: afterDelete.includes('Research') }
})

await step('create tag via sidebar + New tag dialog', async () => {
  await page.locator('.side-mini-btn[title="New tag"]').click()
  await page.waitForSelector('.modal-card')
  await page.keyboard.type('travel')
  await wait(200)
  await shot('b-23-new-tag-dialog')
  const title = await page.locator('.modal-title').textContent()
  const swatches = await page.locator('.color-choice').count()
  await page.locator('.color-choice').nth(2).click()
  await page.locator('.modal-foot .btn.primary').click()
  await wait(500)
  const rows = await page.evaluate(() => [...document.querySelectorAll('.tag-row .side-row-label')].map((e) => e.textContent))
  if (!rows.includes('travel')) throw new Error('tag not created')
  return { title, swatches, tags: rows }
})

// ===========================================================================
// 13. Trash flows
// ===========================================================================
await step('move note to trash with Cmd+Backspace, open Trash with Cmd+3, inspect', async () => {
  // make sure we're in All Notes and the meeting note is selected
  await goAllNotes()
  await page.locator('.note-item', { hasText: 'Meeting Notes E2E' }).click()
  await wait(300)
  await page.keyboard.press('Meta+Backspace')
  await wait(500)
  const afterTrash = await page.evaluate(() => ({
    toast: document.querySelector('.toast')?.textContent,
    stillInList: [...document.querySelectorAll('.note-item-title')].some((e) => e.textContent === 'Meeting Notes E2E')
  }))
  await page.keyboard.press('Meta+Digit3')
  await wait(500)
  const trash = await page.evaluate(() => ({
    listTitle: document.querySelector('.list-title')?.textContent,
    items: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent),
    toolbar: document.querySelector('.trash-toolbar')?.textContent,
    footer: document.querySelector('.list-footer')?.textContent
  }))
  if (trash.listTitle !== 'Trash') throw new Error('Trash view not active: ' + trash.listTitle)
  if (!trash.items.includes('Meeting Notes E2E')) throw new Error('trashed note missing')
  return { afterTrash, trash }
})

await step('trash view: read-only banner, restore via banner, delete forever via dialog', async () => {
  // select Meeting notes
  await page.locator('.note-item', { hasText: 'Meeting Notes E2E' }).click()
  await wait(500)
  const ro = await page.evaluate(() => ({
    banner: document.querySelector('.trash-banner')?.textContent,
    titleReadOnly: document.querySelector('.editor-title-input')?.hasAttribute('readonly'),
    hasEditor: !!document.querySelector('.cm-editor'),
    preview: !!document.querySelector('.markdown-body'),
    moreBtn: !!document.querySelector('.editor-title-actions .icon-btn')
  }))
  await shot('b-24-trash-note-selected')
  // go to edit? readOnly shows preview only probably. restore via banner button
  await page.locator('.trash-banner .btn', { hasText: 'Restore' }).first().click()
  await wait(550)
  const afterRestore = await page.evaluate(() => ({
    items: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent),
    toast: document.querySelector('.toast')?.textContent
  }))
  if (afterRestore.items.includes('Meeting Notes E2E')) throw new Error('restored note still in trash')

  // pick first remaining trashed note (template-created bug report) and delete forever
  const firstTitle = await page.locator('.note-item-title').first().textContent()
  await page.locator('.note-item').first().click()
  await wait(400)
  await page.locator('.trash-banner .btn', { hasText: 'Delete' }).click()
  await page.waitForSelector('.modal-card')
  await wait(250)
  const dialog = await page.evaluate(() => ({
    title: document.querySelector('.modal-title')?.textContent,
    danger: !!document.querySelector('.modal-head-icon.is-danger'),
    submit: document.querySelector('.modal-foot .btn.danger-solid, .modal-foot .btn.danger')?.textContent?.trim()
  }))
  await shot('b-25-delete-forever-dialog')
  await page.locator('.modal-foot .btn.danger-solid, .modal-foot .btn.danger').last().click()
  await wait(550)
  const afterDelete = await page.evaluate(() => ({
    items: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent),
    toast: document.querySelector('.toast')?.textContent
  }))
  if (afterDelete.items.includes(firstTitle)) throw new Error('note not permanently deleted')

  // Empty Trash dialog — cancel keeps the remaining item, then confirm empties the trash
  const beforeEmpty = await page.locator('.note-item').count()
  await page.locator('.trash-toolbar .text-btn', { hasText: 'Empty' }).click()
  await page.waitForSelector('.modal-card')
  await wait(200)
  const emptyDialog = await page.evaluate(() => ({
    title: document.querySelector('.modal-title')?.textContent,
    submit: document.querySelector('.modal-foot .btn.danger-solid, .modal-foot .btn.danger')?.textContent?.trim()
  }))
  await shot('b-26-empty-trash-dialog')
  await page.locator('.modal-foot .btn', { hasText: 'Cancel' }).click()
  await wait(300)
  const afterCancel = await page.locator('.note-item').count()
  await page.locator('.trash-toolbar .text-btn', { hasText: 'Empty' }).click()
  await page.waitForSelector('.modal-card')
  await wait(200)
  await page.locator('.modal-foot .btn.danger-solid').click()
  await wait(600)
  const afterEmpty = await page.evaluate(() => ({
    items: document.querySelectorAll('.note-item').length,
    text: document.querySelector('.note-list')?.textContent?.replace(/\s+/g, ' ').trim().slice(0, 160) ?? null,
    toast: document.querySelector('.toast')?.textContent ?? null
  }))
  if (afterCancel !== beforeEmpty) throw new Error('Cancel should keep trash items: ' + afterCancel + ' vs ' + beforeEmpty)
  if (afterEmpty.items !== 0) throw new Error('Empty Trash failed: ' + JSON.stringify(afterEmpty))
  return { ro, afterRestore, dialog, afterDelete, emptyDialog, beforeEmpty, afterCancel, afterEmpty }
})

// ===========================================================================
// 14. Sidebar toggle + distraction free
// ===========================================================================
await step('sidebar toggle (Cmd+/) and distraction-free (Cmd+Shift+D, Esc)', async () => {
  await goAllNotes()
  await page.keyboard.press('Meta+Slash')
  await wait(450)
  const hidden = await page.evaluate(() => ({
    sidebar: !!document.querySelector('.sidebar'),
    reveal: !!document.querySelector('.reveal-sidebar'),
    appClass: document.querySelector('.app')?.className
  }))
  await shot('b-27-sidebar-hidden')
  await page.keyboard.press('Meta+Slash')
  await wait(450)
  const shown = await page.evaluate(() => !!document.querySelector('.sidebar'))
  await page.keyboard.press('Meta+Shift+KeyD')
  await wait(500)
  const df = await page.evaluate(() => ({
    df: !!document.querySelector('.app.is-distraction-free'),
    sidebar: !!document.querySelector('.sidebar'),
    list: !!document.querySelector('.note-list')
  }))
  await shot('b-28-focus-mode')
  await page.keyboard.press('Escape')
  await wait(450)
  const exited = await page.evaluate(() => ({
    df: !!document.querySelector('.app.is-distraction-free'),
    sidebar: !!document.querySelector('.sidebar')
  }))
  if (hidden.sidebar || !hidden.reveal) throw new Error('sidebar hide failed: ' + JSON.stringify(hidden))
  if (!shown) throw new Error('sidebar show failed')
  if (!df.df || df.sidebar || df.list) throw new Error('distraction free failed: ' + JSON.stringify(df))
  if (exited.df || !exited.sidebar) throw new Error('distraction free exit failed: ' + JSON.stringify(exited))
  return { hidden, shown, df, exited }
})

// ===========================================================================
// 15. Templates workspace: customize built-in, duplicate, delete
// ===========================================================================
await step('templates workspace: customize built-in, rename, duplicate, delete', async () => {
  await page.keyboard.press('Meta+Digit2')
  await wait(600)
  await page.locator('.tpl-item', { hasText: 'Bug report' }).click()
  await wait(450)
  const builtin = await page.evaluate(() => ({
    title: document.querySelector('.tpl-title, .tpl-title-input')?.textContent || document.querySelector('.tpl-title-input')?.value,
    badge: document.querySelector('.tpl-badge')?.textContent,
    note: document.querySelector('.tpl-note')?.textContent?.slice(0, 60),
    buttons: [...document.querySelectorAll('.tpl-meta-row .btn')].map((e) => e.textContent?.trim()),
    editable: !!document.querySelector('.tpl-source-col .cm-content[contenteditable="true"]')
  }))
  await shot('b-29-templates-builtin')
  await page.locator('.tpl-meta-row .btn', { hasText: 'Customize' }).click()
  await wait(650)
  const custom = await page.evaluate(() => ({
    title: document.querySelector('.tpl-title-input')?.value,
    badge: document.querySelector('.tpl-badge')?.textContent,
    buttons: [...document.querySelectorAll('.tpl-meta-row .btn')].map((e) => e.textContent?.trim()),
    customCount: document.querySelector('.side-row.is-active .side-row-count')?.textContent
  }))
  await shot('b-30-templates-customized')
  if (custom.customCount !== '2') throw new Error('expected 2 custom templates: ' + JSON.stringify(custom))

  // rename custom
  await page.locator('.tpl-title-input').fill('Bug report (mine)')
  await wait(400)
  // duplicate
  await page.locator('.tpl-meta-row .btn', { hasText: 'Duplicate' }).click()
  await wait(650)
  const dup = await page.evaluate(() => ({
    customCount: document.querySelector('.side-row.is-active .side-row-count')?.textContent,
    items: [...document.querySelectorAll('.tpl-item .note-item-title')].slice(0, 5).map((e) => e.textContent)
  }))
  // delete the selected duplicate
  const beforeDelete = await page.locator('.tpl-item').count()
  await page.locator('.tpl-meta-row .btn', { hasText: 'Delete' }).click()
  await wait(550)
  const afterDelete = await page.evaluate(() => ({
    customCount: document.querySelector('.side-row.is-active .side-row-count')?.textContent,
    items: [...document.querySelectorAll('.tpl-item .note-item-title')].slice(0, 5).map((e) => e.textContent)
  }))
  if (afterDelete.customCount !== '2') throw new Error('delete template failed: ' + JSON.stringify(afterDelete))
  if (dup.customCount !== '3') throw new Error('duplicate template failed: ' + JSON.stringify(dup))
  return { builtin, custom, dup, beforeDelete, afterDelete }
})

// ===========================================================================
// 16. Settings quick pass + persistence
// ===========================================================================
await step('preferences: General/Editing controls, close via Esc', async () => {
  await goAllNotes()
  await page.keyboard.press('Meta+Comma')
  await page.waitForSelector('.settings-view')
  await wait(450)
  const general = await page.evaluate(() => ({
    header: document.querySelector('.settings-header-title')?.textContent,
    selects: document.querySelectorAll('.settings-view .select-input').length,
    toggles: document.querySelectorAll('.settings-view .switch').length
  }))
  await page.locator('.settings-tab', { hasText: 'Editing' }).click()
  await wait(400)
  await shot('b-31-settings-editing')
  const editing = await page.evaluate(() => ({
    header: document.querySelector('.settings-header-title')?.textContent,
    toggles: document.querySelectorAll('.settings-view .switch').length,
    ranges: document.querySelectorAll('.settings-view input[type=range]').length
  }))
  await page.keyboard.press('Escape')
  await wait(400)
  const closed = await page.evaluate(() => !document.querySelector('.settings-view'))
  if (!closed) throw new Error('Esc did not close preferences')
  return { general, editing, closed }
})

await step('save now, inspect data.json and backup, verify UI-only state is excluded', async () => {
  await page.locator('.save-status').click()
  await wait(900)
  const toast = await page.locator('.toast').last().textContent().catch(() => null)
  const file = join(DATA, 'data.json')
  const backup = join(DATA, 'data.backup.json')
  const raw = JSON.parse(readFileSync(file, 'utf-8'))
  const data = raw.data
  const summary = {
    fileExists: existsSync(file),
    backupExists: existsSync(backup),
    toast,
    topKeys: Object.keys(raw),
    dataKeys: Object.keys(data),
    notes: data.notes?.length,
    templates: data.notes?.filter((n) => n.isTemplate).length,
    trashed: data.notes?.filter((n) => n.deletedAt).length,
    notebooks: data.notebooks?.map((b) => b.name),
    tags: data.tags?.map((t) => t.name),
    themeId: data.settings?.themeId,
    hasMeetingNote: data.notes?.some((n) => n.title === 'Meeting Notes E2E' && !n.deletedAt),
    meetingBook: data.notebooks?.find((b) => b.id === data.notes?.find((n) => n.title === 'Meeting Notes E2E')?.bookId)?.name,
    meetingTags: data.notes
      ?.find((n) => n.title === 'Meeting Notes E2E')
      ?.tags.map((id) => data.tags.find((t) => t.id === id)?.name),
    uiOnlyKeysPresent: ['palette', 'menu', 'dialog', 'templatePicker', 'toasts', 'focusRequest', 'selectedIds', 'view', 'search', 'historyPast'].filter((k) => k in raw || k in data)
  }
  if (!summary.hasMeetingNote) throw new Error('meeting note not saved')
  if (summary.uiOnlyKeysPresent.length) throw new Error('UI-only keys persisted: ' + summary.uiOnlyKeysPresent.join(','))
  if (!summary.backupExists) throw new Error('backup file missing')
  if (summary.trashed !== 0) throw new Error('trash not emptied: ' + summary.trashed)
  if (summary.templates !== 2) throw new Error('unexpected template count: ' + summary.templates)
  if (!summary.notebooks?.includes('Research')) throw new Error('Research notebook missing')
  if (summary.notebooks?.includes('Papers & Essays')) throw new Error('renamed/deleted notebook still present')
  const meeting = data.notes?.find((n) => n.title === 'Meeting Notes E2E')
  const inbox = data.notebooks?.find((b) => b.name === 'Inbox')
  if (!inbox || meeting?.bookId !== inbox.id) throw new Error('meeting note not in Inbox')
  const mt = (meeting?.tags ?? []).map((id) => data.tags?.find((t) => t.id === id)?.name ?? '')
  if (!mt.includes('e2e-tag') || !mt.includes('howto')) throw new Error('meeting tags wrong: ' + JSON.stringify(mt))
  if (data.notes?.some((n) => n.title === 'Bug —' && !n.deletedAt)) throw new Error('template-created bug note still exists')
  if (data.notes?.some((n) => n.title === 'Old draft — abandoned idea')) throw new Error('old draft should have been permanently deleted by Empty Trash')
  return summary
})

console.log('\n=== SUMMARY ===')
for (const r of results) console.log(r.ok ? '✓' : '✗', r.name, r.ok ? '' : '— ' + r.error)
console.log('pageErrors:', pageErrors)
console.log('consoleErrors:', consoleErrors.slice(0, 10))

await app.close()
