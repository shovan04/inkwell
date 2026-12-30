import type { Note } from '../types'

/** Case-insensitive unique title lookup among live, non-template notes. */
export function findNoteByTitle(notes: Note[], title: string): Note | null {
  const needle = title.trim().toLowerCase()
  if (!needle) return null
  const live = notes.filter((n) => !n.deletedAt && !n.isTemplate)
  return live.find((n) => n.title.trim().toLowerCase() === needle) ?? null
}

export interface NotePickerResult {
  note: Note
  score: number
}

/** Lightweight title search for the `[[` note-link picker: prefers prefix and word-boundary matches. */
export function searchNotesByTitle(notes: Note[], query: string, excludeId?: string, limit = 8): Note[] {
  const q = query.trim().toLowerCase()
  const live = notes.filter((n) => !n.deletedAt && !n.isTemplate && n.id !== excludeId)
  if (!q) {
    return live
      .sort((a, b) => b.updatedAt - a.updatedAt)
      .slice(0, limit)
  }
  const scored: NotePickerResult[] = []
  for (const n of live) {
    const title = (n.title.trim() || 'Untitled').toLowerCase()
    let score = 0
    const idx = title.indexOf(q)
    if (idx === 0) score = 100
    else if (idx > 0) score = title[idx - 1] === ' ' ? 80 : 60
    else if (q.split(/\s+/).every((part) => title.includes(part))) score = 40
    else if (fuzzyLike(q, title)) score = 20
    if (score === 0) continue
    if (n.body.toLowerCase().includes(q)) score += 4
    scored.push({ note: n, score })
  }
  scored.sort((a, b) => b.score - a.score || b.note.updatedAt - a.note.updatedAt)
  return scored.slice(0, limit).map((r) => r.note)
}

function fuzzyLike(q: string, text: string): boolean {
  let qi = 0
  for (let i = 0; i < text.length && qi < q.length; i++) {
    if (text[i] === q[qi]) qi++
  }
  return qi === q.length
}
