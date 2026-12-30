import { createRequire } from 'module'
import { mkdirSync, rmSync, writeFileSync, readFileSync, existsSync } from 'fs'
import { tmpdir } from 'os'
import { dirname, join } from 'path'
import { fileURLToPath } from 'url'

const PROJECT = dirname(dirname(fileURLToPath(import.meta.url)))
const require = createRequire(join(PROJECT, 'package.json'))
const { _electron: electron } = require('playwright-core')

const BASE = process.env.E2E_BASE || join(tmpdir(), 'inkwell-e2e')
const SHOTS = join(BASE, 'shots-backup')
const DATA = join(BASE, 'e2e3-data')
const BACKUP = join(DATA, 'backup.json')
const MD1 = join(DATA, 'imported-one.md')
const MD2 = join(DATA, 'second.md')
rmSync(DATA, { recursive: true, force: true })
mkdirSync(DATA, { recursive: true })
mkdirSync(SHOTS, { recursive: true })
writeFileSync(MD1, '---\ntitle: Imported One\ntags: [alpha]\nstatus: active\n---\n\n# Ignored H1\n\nBody of imported one with **bold**.\n')
writeFileSync(MD2, '# Second Import\n\nJust some notes.\n')

const results = []
const pageErrors = []
const consoleErrors = []

const app = await electron.launch({ args: ['.'], cwd: PROJECT, env: { ...process.env, INKWELL_USER_DATA: DATA } })
const page = await app.firstWindow()
page.setDefaultTimeout(9000)
page.on('pageerror', (err) => pageErrors.push(err.message))
page.on('console', (msg) => {
  if (msg.type() === 'error') consoleErrors.push(msg.text())
})

await page.waitForSelector('.app', { timeout: 20000 })
await page.waitForTimeout(700)
const wait = (ms) => page.waitForTimeout(ms)
const shot = async (name) => page.screenshot({ path: join(SHOTS, name + '.png') })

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

const patchDialogs = async (savePath, openPaths) => {
  const assignments = []
  if (savePath) assignments.push(`dialog.showSaveDialog = async () => ({ canceled: false, filePath: ${JSON.stringify(savePath)} })`)
  if (openPaths) assignments.push(`dialog.showOpenDialog = async () => ({ canceled: false, filePaths: ${JSON.stringify(openPaths)} })`)
  const fn = new Function(
    `return (async () => { const { dialog } = process.mainModule.require('electron'); ${assignments.join(';\n')};\nreturn true })`
  )()
  await app.evaluate(fn)
}

const closeSettings = async () => {
  const open = await page.evaluate(() => !!document.querySelector('.settings-view'))
  if (!open) return
  await page.locator('.settings-header .icon-btn').click()
  await wait(450)
  const stillOpen = await page.evaluate(() => !!document.querySelector('.settings-view'))
  if (stillOpen) throw new Error('settings did not close')
}

const liveNotes = () =>
  page.evaluate(() => ({
    count: document.querySelectorAll('.note-item').length,
    titles: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent)
  }))

// ===========================================================================
// 1. Link picker
// ===========================================================================
await step('note link picker inserts a markdown link', async () => {
  await page.keyboard.press('Meta+KeyN')
  await wait(500)
  await page.keyboard.type('Link Target')
  await wait(200)
  await page.locator('.cm-content').click()
  await page.keyboard.insertText('See [[')
  await wait(600)
  const opened = await page.evaluate(() => ({
    picker: !!document.querySelector('.link-picker'),
    input: document.querySelector('.link-picker-input')?.value ?? null,
    items: [...document.querySelectorAll('.link-picker-item-title')].map((e) => e.textContent).slice(0, 5)
  }))
  if (!opened.picker) throw new Error('link picker did not open')
  await page.locator('.link-picker-input').fill('Keyboard')
  await wait(400)
  const filtered = await page.evaluate(() => [...document.querySelectorAll('.link-picker-item-title')].map((e) => e.textContent))
  await page.keyboard.press('Enter')
  await wait(500)
  const after = await page.evaluate(() => ({
    pickerGone: !document.querySelector('.link-picker'),
    text: (document.querySelector('.cm-content')?.textContent ?? '').replace(/\s+/g, ' ').trim()
  }))
  if (!after.pickerGone) throw new Error('link picker did not close')
  if (!after.text.includes('[Keyboard Shortcuts](inkwell://note/note-shortcuts)')) throw new Error('link not inserted: ' + after.text)
  return { opened, filtered, after }
})

// ===========================================================================
// 2. Apply template to an existing note
// ===========================================================================
await step('apply template to an existing note (merge tags/status, keep title)', async () => {
  await page.locator('.note-item', { hasText: 'Capture ideas here' }).click()
  await wait(400)
  await openPalette('>')
  await page.keyboard.type('use template')
  await wait(350)
  await page.keyboard.press('Enter')
  await page.waitForSelector('.picker-card')
  await wait(500)
  const warn = await page.evaluate(() => document.querySelector('.picker-warning')?.textContent ?? null)
  await page.locator('.picker-item', { hasText: 'Bug report' }).first().click()
  await wait(300)
  const pre = await page.evaluate(() => ({
    preview: document.querySelector('.picker-preview-title')?.textContent ?? null,
    warning: !!document.querySelector('.picker-warning')
  }))
  if (pre.preview !== 'Bug report') throw new Error('wrong template selected: ' + pre.preview)
  if (!pre.warning) throw new Error('expected warning for non-empty target note')
  await page.locator('.picker-actions .btn', { hasText: 'Apply to This Note' }).click()
  await wait(700)
  const after = await page.evaluate(() => ({
    pickerGone: !document.querySelector('.picker-card'),
    title: document.querySelector('.editor-title-input')?.value,
    bodyStart: (document.querySelector('.cm-content')?.textContent ?? '').slice(0, 40),
    tags: [...document.querySelectorAll('.editor-meta-row .tag-chip-label')].map((e) => e.textContent),
    status: document.querySelector('.editor-meta-row .meta-btn[title="Set status"]')?.textContent?.trim() ?? null
  }))
  if (!after.pickerGone) throw new Error('picker did not close')
  if (after.title !== 'Capture ideas here') throw new Error('title changed: ' + after.title)
  if (!after.bodyStart.startsWith('## Summary')) throw new Error('body not replaced: ' + after.bodyStart)
  if (!after.tags.includes('bug')) throw new Error('tag missing: ' + JSON.stringify(after.tags))
  if (after.status !== 'Active') throw new Error('status not applied: ' + after.status)
  return { ...after, previewTitle: pre.preview, warningShown: pre.warning }
})

// ===========================================================================
// 3. Export backup → trash a note → restore from backup
// ===========================================================================
await step('export backup, trash a note, then restore the workspace from the backup', async () => {
  await page.locator('.save-status').click()
  await wait(800)
  const before = await liveNotes()
  if (!before.titles.includes('Link Target')) throw new Error('Link Target missing before export')

  // Export the current workspace first, so the backup has Link Target still live.
  await page.keyboard.press('Meta+Comma')
  await page.waitForSelector('.settings-view')
  await wait(450)
  await page.locator('.settings-tab', { hasText: 'Data & Backup' }).click()
  await wait(400)
  await patchDialogs(BACKUP, [BACKUP])
  await page.locator('.pref-btn-grid .btn', { hasText: 'Export Backup' }).click()
  await wait(900)
  const exported = existsSync(BACKUP) ? JSON.parse(readFileSync(BACKUP, 'utf-8')) : null
  if (!exported) throw new Error('backup file not written')
  if (!exported.data || !Array.isArray(exported.data.notes)) throw new Error('backup payload malformed')
  if (!exported.data.notes.some((n) => n.title === 'Link Target' && !n.deletedAt)) {
    throw new Error('backup missing live Link Target: ' + JSON.stringify(exported.data.notes.filter((n) => /Link Target|Capture/.test(n.title)).map((n) => ({ title: n.title, deleted: !!n.deletedAt }))))
  }
  if (!exported.data.settings) throw new Error('backup missing settings')
  const toast = await page.locator('.toast').last().textContent().catch(() => null)
  await closeSettings()

  // Trash Link Target, then restore the whole workspace from the backup.
  await page.locator('.note-item', { hasText: 'Link Target' }).click()
  await wait(300)
  await page.keyboard.press('Meta+Backspace')
  await wait(600)
  const afterTrash = await liveNotes()
  if (afterTrash.count >= before.count) throw new Error('note not trashed')

  await page.keyboard.press('Meta+Comma')
  await page.waitForSelector('.settings-view')
  await wait(450)
  await page.locator('.settings-tab', { hasText: 'Data & Backup' }).click()
  await wait(400)
  await page.locator('.pref-btn-grid .btn', { hasText: 'Import Backup' }).click()
  await page.waitForSelector('.modal-card')
  await wait(250)
  const dialog = await page.evaluate(() => ({
    title: document.querySelector('.modal-title')?.textContent,
    submit: document.querySelector('.modal-foot .btn.danger-solid')?.textContent?.trim()
  }))
  await shot('c-02-import-backup-dialog')
  await page.locator('.modal-foot .btn.danger-solid').click()
  await wait(900)
  const afterRestore = await liveNotes()
  if (!afterRestore.titles.includes('Link Target')) throw new Error('backup restore did not bring Link Target back: ' + JSON.stringify(afterRestore.titles.slice(0, 8)))
  if (afterRestore.count !== before.count) throw new Error(`count restored expected ${before.count}, got ${afterRestore.count}`)
  await closeSettings()
  return { before, afterTrash, exportedNotes: exported.data.notes.length, toast, dialog, afterRestore }
})

// ===========================================================================
// 4. Import Markdown files
// ===========================================================================
await step('import Markdown files into an Imported notebook', async () => {
  await page.keyboard.press('Meta+Comma')
  await page.waitForSelector('.settings-view')
  await wait(450)
  await page.locator('.settings-tab', { hasText: 'Data & Backup' }).click()
  await wait(400)
  await patchDialogs(null, [MD1, MD2])
  await page.locator('.pref-btn-grid .btn', { hasText: 'Import Markdown Files' }).click()
  await wait(1200)
  await closeSettings()
  await wait(400)
  const imported = await page.evaluate(() => ({
    notebooks: [...document.querySelectorAll('.side-row.book-row .side-row-label')].map((e) => e.textContent),
    listTitle: document.querySelector('.list-title')?.textContent
  }))
  if (!imported.notebooks.includes('Imported')) throw new Error('Imported notebook not created: ' + JSON.stringify(imported))
  if (imported.listTitle !== 'Imported') throw new Error('Imported notebook not opened: ' + imported.listTitle)
  const names = await page.evaluate(() => [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent))
  if (!names.includes('Imported One') || !names.includes('Second Import')) throw new Error('imported notes missing: ' + JSON.stringify(names))
  await page.locator('.note-item', { hasText: 'Imported One' }).click()
  await wait(500)
  const body = await page.evaluate(() => (document.querySelector('.cm-content')?.textContent ?? '').replace(/\s+/g, ' ').trim())
  if (!body.includes('Body of imported one')) throw new Error('body missing: ' + body)
  if (body.includes('title: Imported One') || body.includes('---')) throw new Error('frontmatter not stripped: ' + body)
  if (!body.startsWith('# Ignored H1')) throw new Error('expected H1 to stay in the body when frontmatter title exists: ' + body)
  await page.locator('.note-item', { hasText: 'Second Import' }).click()
  await wait(400)
  const body2 = await page.evaluate(() => (document.querySelector('.cm-content')?.textContent ?? '').replace(/\s+/g, ' ').trim())
  if (body2 !== 'Just some notes.') throw new Error('second import body wrong: ' + body2)
  return { imported, names, body, body2 }
})

// ===========================================================================
// 5. Pin / unpin
// ===========================================================================
await step('pin and unpin a note (Cmd+Shift+P, Pinned view)', async () => {
  await page.locator('.note-item', { hasText: 'Second Import' }).click()
  await wait(300)
  await page.keyboard.press('Meta+Shift+KeyP')
  await wait(500)
  const pinned = await page.evaluate(() => ({
    isPinned: !!document.querySelector('.note-item.is-selected .note-pin'),
    pinnedView: document.querySelector('.list-title')?.textContent
  }))
  await page.locator('.side-row', { hasText: 'Pinned' }).first().click()
  await wait(400)
  const pinnedView = await page.evaluate(() => ({
    listTitle: document.querySelector('.list-title')?.textContent,
    titles: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent)
  }))
  if (!pinned.isPinned) throw new Error('note did not pin')
  if (pinnedView.listTitle !== 'Pinned Notes' || !pinnedView.titles.includes('Second Import')) throw new Error('not visible in Pinned view: ' + JSON.stringify(pinnedView))
  // unpin via the note context menu
  await page.locator('.note-item', { hasText: 'Second Import' }).click({ button: 'right' })
  await page.waitForSelector('.menu')
  const menuItems = await page.evaluate(() => [...document.querySelectorAll('.menu-item-label')].map((e) => e.textContent))
  await page.locator('.menu-item', { hasText: 'Unpin Note' }).click()
  await wait(600)
  const after = await page.evaluate(() => ({
    listTitle: document.querySelector('.list-title')?.textContent,
    titles: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent)
  }))
  if (after.titles.includes('Second Import')) throw new Error('note did not unpin: ' + JSON.stringify(after))
  return { pinned, pinnedView, menuItems, after }
})

// ===========================================================================
// 6. Export note as Markdown / HTML
// ===========================================================================
await step('export note as Markdown and HTML', async () => {
  const mdOut = join(DATA, 'export-note.md')
  const htmlOut = join(DATA, 'export-note.html')
  await page.keyboard.press('Meta+Digit1')
  await wait(500)
  await page.locator('.note-item', { hasText: 'Second Import' }).click()
  await wait(400)
  await page.locator('.note-item', { hasText: 'Second Import' }).click({ button: 'right' })
  await page.waitForSelector('.menu')
  await patchDialogs(mdOut, null)
  await page.locator('.menu-item', { hasText: 'Export as Markdown' }).click()
  await wait(900)
  const md = existsSync(mdOut) ? readFileSync(mdOut, 'utf-8') : null
  if (!md) throw new Error('Markdown export not written')
  if (!md.includes('title: "Second Import"')) throw new Error('markdown header missing: ' + md.slice(0, 120))
  if (!md.includes('Just some notes.')) throw new Error('markdown body missing')

  await page.locator('.note-item', { hasText: 'Second Import' }).click({ button: 'right' })
  await page.waitForSelector('.menu')
  await patchDialogs(htmlOut, null)
  await page.locator('.menu-item', { hasText: 'Export as HTML' }).click()
  await wait(900)
  const html = existsSync(htmlOut) ? readFileSync(htmlOut, 'utf-8') : null
  if (!html) throw new Error('HTML export not written')
  if (!html.startsWith('<!doctype html>')) throw new Error('not a standalone HTML page')
  if (!html.includes('Just some notes.')) throw new Error('HTML body missing')
  return { mdBytes: md.length, htmlBytes: html.length, mdHead: md.slice(0, 80) }
})

// ===========================================================================
// 7. Relaunch and verify persistence
// ===========================================================================
await step('relaunch keeps notes, tags, theme and imported data', async () => {
  await page.keyboard.press('Escape')
  await wait(400)
  await page.locator('.save-status').click()
  await wait(900)
  const before = await page.evaluate(() => ({
    theme: document.documentElement.dataset.theme,
    notes: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent)
  }))
  await app.close()
  await new Promise((r) => setTimeout(r, 500))
  const relaunch = await electron.launch({ args: ['.'], cwd: PROJECT, env: { ...process.env, INKWELL_USER_DATA: DATA } })
  const page2 = await relaunch.firstWindow()
  page2.setDefaultTimeout(9000)
  page2.on('pageerror', (err) => pageErrors.push('relaunch: ' + err.message))
  const wait2 = (ms) => page2.waitForTimeout(ms)
  await page2.waitForSelector('.app', { timeout: 20000 })
  await wait2(900)
  const after = await page2.evaluate(() => ({
    theme: document.documentElement.dataset.theme,
    title: document.querySelector('.editor-title-input')?.value ?? null,
    listTitle: document.querySelector('.list-title')?.textContent ?? null,
    notes: [...document.querySelectorAll('.note-item-title')].map((e) => e.textContent),
    hasImported: [...document.querySelectorAll('.side-row.book-row .side-row-label')].map((e) => e.textContent).includes('Imported'),
    hasBugTag: [...document.querySelectorAll('.tag-row .side-row-label')].map((e) => e.textContent).includes('bug')
  }))
  const raw = readFileSync(join(DATA, 'data.json'), 'utf-8')
  const envelope = JSON.parse(raw)
  const data = envelope.data ?? envelope
  const capture = data.notes?.find((n) => n.title === 'Capture ideas here')
  const link = data.notes?.find((n) => n.title === 'Link Target')
  if (!Array.isArray(data.notes)) throw new Error('data.json missing notes: ' + Object.keys(envelope).join(','))
  const importedBook = data.notebooks?.find((b) => b.name === 'Imported')
  const checks = {
    theme: after.theme === 'midnight',
    linkAlive: !!link && !link.deletedAt,
    captureBody: /## Summary/.test(capture?.body ?? ''),
    captureTagBug: (capture?.tags ?? []).some((id) => data.tags?.find((t) => t.id === id)?.name === 'bug'),
    importedNotebook: !!importedBook,
    importedNotes: importedBook ? data.notes.filter((n) => !n.deletedAt && n.bookId === importedBook.id).map((n) => n.title).sort() : [],
    pinsPersisted: true
  }
  if (!checks.linkAlive) throw new Error('Link Target not persisted')
  if (!checks.captureBody || !checks.captureTagBug) throw new Error('template merge not persisted')
  if (!checks.importedNotebook || checks.importedNotes.length !== 2) throw new Error('imports not persisted: ' + JSON.stringify(checks.importedNotes))
  if (after.theme !== 'midnight') throw new Error('theme changed on relaunch')
  if (!after.hasBugTag) throw new Error('bug tag missing after relaunch')
  const okAll = Object.values(checks).every(Boolean)
  if (!okAll) throw new Error('persistence checks failed: ' + JSON.stringify(checks))
  await page2.screenshot({ path: join(SHOTS, 'c-03-relaunch.png') })
  await relaunch.close()
  return { before: before.notes.slice(0, 8), afterTitle: after.title, listTitle: after.listTitle, dataBytes: raw.length, checks }
})

console.log('\n=== SUMMARY ===')
for (const r of results) console.log(r.ok ? '✓' : '✗', r.name, r.ok ? '' : '— ' + r.error)
console.log('pageErrors:', pageErrors)
console.log('consoleErrors:', consoleErrors.slice(0, 10))

await app.close().catch(() => {})
process.exit(results.every((r) => r.ok) && pageErrors.length === 0 ? 0 : 1)