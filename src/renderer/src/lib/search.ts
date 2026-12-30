import type { Notebook, Note, NoteStatus, Tag } from '../types'
import { notebookPathLabel, notebookTreeIds } from './notebooks'
import { normaliseStatusValue } from './text'

export type QualifierKey = 'book' | 'tag' | 'status' | 'title' | 'body'

export interface Qualifier {
  key: QualifierKey
  value: string
  negated: boolean
}

export interface ParsedQuery {
  /** Positive free terms (single words or quoted phrases). Every one must match. */
  terms: string[]
  negatedTerms: string[]
  qualifiers: Qualifier[]
  /** True when the query has no searchable content. */
  empty: boolean
}

export interface QueryContext {
  notebooks: Notebook[]
  tags: Tag[]
}

const QUALIFIER_KEYS: QualifierKey[] = ['book', 'tag', 'status', 'title', 'body']

interface RawToken {
  text: string
  negated: boolean
}

function tokenize(input: string): RawToken[] {
  const tokens: RawToken[] = []
  let text = ''
  let negated = false
  let hasContent = false
  let quote: '"' | "'" | null = null

  const flush = (): void => {
    if (hasContent || text.length > 0) tokens.push({ text, negated })
    text = ''
    negated = false
    hasContent = false
  }

  for (let i = 0; i < input.length; i++) {
    const ch = input[i]
    if (quote) {
      if (ch === quote) quote = null
      else text += ch
      continue
    }
    if (ch === '"' || ch === "'") {
      quote = ch
      hasContent = true
      continue
    }
    if (/\s/.test(ch)) {
      flush()
      continue
    }
    if (ch === '-' && text.length === 0 && !hasContent) {
      negated = true
      hasContent = true
      continue
    }
    text += ch
    hasContent = true
  }
  flush()
  return tokens
}

export function parseQuery(query: string): ParsedQuery {
  const raw = tokenize(query.trim())
  const terms: string[] = []
  const negatedTerms: string[] = []
  const qualifiers: Qualifier[] = []

  for (const tok of raw) {
    const m = tok.text.match(/^([a-zA-Z]+):(.*)$/)
    if (m) {
      const key = m[1].toLowerCase() as QualifierKey
      const value = m[2].trim()
      if (QUALIFIER_KEYS.includes(key) && value.length > 0) {
        qualifiers.push({ key, value, negated: tok.negated })
        continue
      }
    }
    if (!tok.text.trim()) continue
    if (tok.negated) negatedTerms.push(tok.text)
    else terms.push(tok.text)
  }

  const hasPositive = terms.length > 0 || qualifiers.some((q) => !q.negated)
  return {
    terms,
    negatedTerms,
    qualifiers,
    empty: raw.length === 0 || (!hasPositive && negatedTerms.length === 0 && qualifiers.length === 0)
  }
}

function resolveStatus(value: string): NoteStatus | null {
  const v = normaliseStatusValue(value)
  const all: NoteStatus[] = ['none', 'active', 'onHold', 'completed', 'dropped']
  return all.find((s) => normaliseStatusValue(s) === v) ?? null
}

function matchQualifier(note: Note, q: Qualifier, ctx: QueryContext): boolean {
  const value = q.value.toLowerCase()
  switch (q.key) {
    case 'book': {
      // Matches a notebook by id, name or full path, and includes its sub-notebooks
      // (the same rule the note list uses when a notebook is selected).
      const targets = ctx.notebooks.filter(
        (b) =>
          b.id.toLowerCase() === value ||
          b.name.toLowerCase() === value ||
          notebookPathLabel(ctx.notebooks, b.id).toLowerCase() === value
      )
      if (targets.length === 0) return false
      const ids = new Set<string>()
      for (const t of targets) {
        for (const id of notebookTreeIds(ctx.notebooks, t.id)) ids.add(id)
      }
      return ids.has(note.bookId)
    }
    case 'tag': {
      const described = q.value.startsWith('tag:') ? q.value.slice(4) : q.value
      const matchingIds = ctx.tags
        .filter((t) => t.id.toLowerCase() === described.toLowerCase() || t.name.toLowerCase() === described.toLowerCase())
        .map((t) => t.id)
      return note.tags.some((id) => matchingIds.includes(id))
    }
    case 'status': {
      const s = resolveStatus(q.value)
      return s !== null && note.status === s
    }
    case 'title':
      return note.title.toLowerCase().includes(value)
    case 'body':
      return note.body.toLowerCase().includes(value)
    default:
      return false
  }
}

function countOccurrences(haystack: string, needle: string): number {
  if (!needle) return 0
  let count = 0
  let idx = 0
  while (count < 40) {
    const found = haystack.indexOf(needle, idx)
    if (found === -1) break
    count++
    idx = found + needle.length
  }
  return count
}

/**
 * Returns true when the note satisfies every positive condition and none of the exclusions.
 * A query made only of exclusions (e.g. `-tag:work`) matches nothing, mirroring Inkdrop's rule
 * that a query needs something positive to look for.
 */
export function matchesQuery(note: Note, parsed: ParsedQuery, ctx: QueryContext): boolean {
  if (parsed.empty) return true

  const hasPositive = parsed.terms.length > 0 || parsed.qualifiers.some((q) => !q.negated)
  if (!hasPositive) return false

  const title = note.title.toLowerCase()
  const body = note.body.toLowerCase()
  const haystack = title + '\n' + body

  for (const term of parsed.terms) {
    if (!haystack.includes(term.toLowerCase())) return false
  }
  for (const term of parsed.negatedTerms) {
    if (haystack.includes(term.toLowerCase())) return false
  }
  for (const q of parsed.qualifiers) {
    const ok = matchQualifier(note, q, ctx)
    if (q.negated ? ok : !ok) return false
  }
  return true
}

/** Relevance score used only for ordering search results. */
export function scoreNote(note: Note, parsed: ParsedQuery): number {
  if (parsed.empty) return 0
  const title = note.title.toLowerCase()
  const body = note.body.toLowerCase()
  let score = 0
  for (const term of parsed.terms) {
    const t = term.toLowerCase()
    if (title.includes(t)) score += 10
    score += Math.min(6, countOccurrences(body, t)) * 2
  }
  for (const q of parsed.qualifiers) {
    if (q.negated) continue
    const v = q.value.toLowerCase()
    if (q.key === 'title' && title.includes(v)) score += 6
    if (q.key === 'body') score += Math.min(6, countOccurrences(body, v)) * 2
    score += 1
  }
  return score
}

/** Strings to highlight in the note list. Positive conditions only. */
export function highlightTerms(parsed: ParsedQuery): string[] {
  const out: string[] = [...parsed.terms]
  for (const q of parsed.qualifiers) {
    if (q.negated) continue
    if (q.key === 'title' || q.key === 'body') out.push(q.value)
  }
  return Array.from(new Set(out.filter(Boolean)))
}
