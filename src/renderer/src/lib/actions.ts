import { useStore, normalisePersisted } from '../store/useStore'
import { getTheme } from '../data/themes'
import type { Note } from '../types'
import { noteToHtml, noteToMarkdown } from './export'
import { noteLinkUrl } from './links'
import { renderMarkdown } from './markdown'
import { findNoteByTitle } from './noteLookup'
import { platform } from './platform'

export async function copyText(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text)
      return true
    }
  } catch {
    /* fall through to the legacy path */
  }
  try {
    const ta = document.createElement('textarea')
    ta.value = text
    ta.style.position = 'fixed'
    ta.style.top = '-1000px'
    ta.style.opacity = '0'
    document.body.appendChild(ta)
    ta.focus()
    ta.select()
    const ok = document.execCommand('copy')
    document.body.removeChild(ta)
    return ok
  } catch {
    return false
  }
}

function safeFileName(title: string): string {
  return (
    (title.trim() || 'Untitled')
      .replace(/[\\/:*?"<>|]+/g, '')
      .replace(/\s+/g, ' ')
      .slice(0, 80)
      .trim() || 'Untitled'
  )
}

export function noteLinkMarkdown(note: Pick<Note, 'id' | 'title'>, titleOverride?: string): string {
  const label = (titleOverride ?? note.title).trim() || 'Untitled'
  return `[${label}](${noteLinkUrl(note.id)})`
}

export async function copyNoteLink(noteId?: string): Promise<void> {
  const s = useStore.getState()
  const note = s.notes.find((n) => n.id === (noteId ?? s.selectedNoteId))
  if (!note) return
  const ok = await copyText(noteLinkMarkdown(note))
  s.pushToast(ok ? 'Note link copied' : 'Could not copy the note link', { kind: ok ? 'info' : 'error' })
}

export async function copyNoteMarkdown(noteId?: string): Promise<void> {
  const s = useStore.getState()
  const note = s.notes.find((n) => n.id === (noteId ?? s.selectedNoteId))
  if (!note) return
  const ok = await copyText(noteToMarkdown(note, s.notebooks, s.tags))
  s.pushToast(ok ? 'Note copied as Markdown' : 'Could not copy the note', { kind: ok ? 'info' : 'error' })
}

export function resolveWikiLinkFromStore(title: string): { id: string; title: string } | null {
  const s = useStore.getState()
  const found = findNoteByTitle(s.notes, title)
  return found ? { id: found.id, title: found.title } : null
}

export async function exportNote(noteId: string, format: 'md' | 'html'): Promise<void> {
  const s = useStore.getState()
  const note = s.notes.find((n) => n.id === noteId)
  if (!note) return
  const base = safeFileName(note.title)
  let content: string
  let ext: string
  let label: string
  if (format === 'md') {
    content = noteToMarkdown(note, s.notebooks, s.tags)
    ext = 'md'
    label = 'Markdown'
  } else {
    const html = renderMarkdown(note.body, { resolveWikiLink: resolveWikiLinkFromStore })
    content = noteToHtml(note, html, getTheme(s.settings.themeId))
    ext = 'html'
    label = 'HTML'
  }
  const res = await platform.exportFile({ defaultName: `${base}.${ext}`, content, ext, label })
  if (res && typeof res === 'object' && 'error' in res) {
    s.pushToast('Export failed: ' + res.error, { kind: 'error' })
    return
  }
  if (typeof res === 'string') {
    s.pushToast(format === 'md' ? 'Exported as Markdown' : 'Exported as HTML', {
      kind: 'success',
      actionLabel: 'Show in Folder',
      onAction: () => {
        void platform.showItemInFolder(res)
      }
    })
  }
}

export async function exportBackup(): Promise<void> {
  const s = useStore.getState()
  const payload = {
    version: 1,
    app: 'inkwell',
    exportedAt: new Date().toISOString(),
    data: { notebooks: s.notebooks, tags: s.tags, notes: s.notes, settings: s.settings }
  }
  const date = new Date().toISOString().slice(0, 10)
  const res = await platform.exportBackup({ defaultName: `inkwell-backup-${date}.json`, content: JSON.stringify(payload, null, 2) })
  if (res && typeof res === 'object' && 'error' in res) {
    s.pushToast('Backup failed: ' + res.error, { kind: 'error' })
    return
  }
  if (typeof res === 'string') {
    s.pushToast('Backup exported', {
      kind: 'success',
      actionLabel: 'Show in Folder',
      onAction: () => {
        void platform.showItemInFolder(res)
      }
    })
  }
}

export async function chooseImportBackup(): Promise<void> {
  const s = useStore.getState()
  const res = await platform.importBackup()
  if (!res.ok) {
    if (!res.canceled) s.pushToast(res.error ?? 'Could not read that backup', { kind: 'error' })
    return
  }
  const normalised = normalisePersisted(res.parsed)
  if (!normalised) {
    s.pushToast('That file is not a valid Inkwell backup', { kind: 'error' })
    return
  }
  s.openDialog({ kind: 'confirm-import-backup', data: normalised, path: res.path ?? 'backup file' })
}

export async function importMarkdownFiles(): Promise<void> {
  const s = useStore.getState()
  const files = await platform.pickMarkdownFiles()
  if (files.length === 0) return
  s.importMarkdownFiles(files)
}
