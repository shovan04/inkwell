import type { Notebook, Note } from '../types'

export function childNotebooks(notebooks: Notebook[], parentId: string | null): Notebook[] {
  return notebooks.filter((n) => n.parentId === parentId).sort((a, b) => a.createdAt - b.createdAt)
}

/** Ids of a notebook and every notebook nested inside it. */
export function notebookTreeIds(notebooks: Notebook[], rootId: string): Set<string> {
  const ids = new Set<string>([rootId])
  let changed = true
  while (changed) {
    changed = false
    for (const n of notebooks) {
      if (n.parentId && ids.has(n.parentId) && !ids.has(n.id)) {
        ids.add(n.id)
        changed = true
      }
    }
  }
  return ids
}

/** Root → node path. Returns [] for unknown ids. */
export function notebookPath(notebooks: Notebook[], id: string | null | undefined): Notebook[] {
  const path: Notebook[] = []
  const seen = new Set<string>()
  let cur = notebooks.find((n) => n.id === id)
  while (cur && !seen.has(cur.id)) {
    path.unshift(cur)
    seen.add(cur.id)
    cur = cur.parentId ? notebooks.find((n) => n.id === cur!.parentId) : undefined
  }
  return path
}

export function notebookPathLabel(notebooks: Notebook[], id: string | null | undefined, sep = ' / '): string {
  return notebookPath(notebooks, id)
    .map((n) => n.name)
    .join(sep)
}

export interface FlatNotebook {
  notebook: Notebook
  depth: number
  path: Notebook[]
}

/** Pre-order flattening of the notebook forest, safe against orphans and cycles. */
export function flattenNotebooks(notebooks: Notebook[]): FlatNotebook[] {
  const out: FlatNotebook[] = []
  const visited = new Set<string>()
  const walk = (parentId: string | null, depth: number, path: Notebook[]): void => {
    for (const nb of childNotebooks(notebooks, parentId)) {
      if (visited.has(nb.id)) continue
      visited.add(nb.id)
      const nextPath = [...path, nb]
      out.push({ notebook: nb, depth, path: nextPath })
      walk(nb.id, depth + 1, nextPath)
    }
  }
  walk(null, 0, [])
  // Append orphans so nothing ever disappears from the UI.
  for (const nb of notebooks) {
    if (!visited.has(nb.id)) {
      visited.add(nb.id)
      out.push({ notebook: nb, depth: 0, path: [nb] })
    }
  }
  return out
}

/** Number of live (non-trashed, non-template) notes inside a notebook tree. */
export function countNotesInTree(notes: Note[], notebooks: Notebook[], rootId: string): number {
  const ids = notebookTreeIds(notebooks, rootId)
  let count = 0
  for (const n of notes) {
    if (n.isTemplate || n.deletedAt) continue
    if (ids.has(n.bookId)) count++
  }
  return count
}

export function safeBookId(notebooks: Notebook[], id: string | null | undefined): string {
  if (id && notebooks.some((n) => n.id === id)) return id
  return notebooks.find((n) => n.parentId === null)?.id ?? ''
}
