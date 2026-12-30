export function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

/** Removes a leading YAML frontmatter block (`--- ... ---`) if present. */
export function stripFrontmatter(src: string): string {
  if (!/^---\s*\r?\n/.test(src)) return src
  const m = src.match(/^---\s*\r?\n[\s\S]*?\r?\n---\s*(\r?\n|$)/)
  return m ? src.slice(m[0].length) : src
}

/** Rough Markdown → plain text, used for list snippets, template descriptions and search excerpts. */
export function stripMarkdown(src: string): string {
  let s = stripFrontmatter(src)
  s = s.replace(/```[\s\S]*?```/g, ' ')
  s = s.replace(/~~~[\s\S]*?~~~/g, ' ')
  s = s.replace(/\$\$[\s\S]*?\$\$/g, ' ')
  s = s.replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
  s = s.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
  s = s.replace(/\[\[([^\]|]+)(?:\|([^\]]+))?\]\]/g, (_m, a: string, b?: string) => b || a)
  s = s.replace(/`([^`]*)`/g, '$1')
  s = s.replace(/^#{1,6}\s+/gm, '')
  s = s.replace(/^\s{0,3}>\s?/gm, '')
  s = s.replace(/^\s*[-*+]\s+\[[ xX]\]\s+/gm, '')
  s = s.replace(/^\s*[-*+]\s+/gm, '')
  s = s.replace(/^\s*\d+[.)]\s+/gm, '')
  s = s.replace(/^\s*\|?[\s:|-]+\|?\s*$/gm, ' ')
  s = s.replace(/\|/g, ' ')
  s = s.replace(/(\*\*|__)(.*?)\1/g, '$2')
  s = s.replace(/(\*|_)(.*?)\1/g, '$2')
  s = s.replace(/~~(.*?)~~/g, '$1')
  s = s.replace(/\$([^$\n]+)\$/g, '$1')
  s = s.replace(/<\/?[a-zA-Z][^>]*>/g, ' ')
  s = s.replace(/\\([\\`*_{}[\]()#+\-.!])/g, '$1')
  s = s.replace(/\s+/g, ' ').trim()
  return s
}

export function snippet(body: string, maxLen = 150): string {
  const text = stripMarkdown(body)
  if (text.length <= maxLen) return text
  return text.slice(0, maxLen).trimEnd() + '…'
}

/** Finds the first occurrence of any term in already-plain text and returns a window around it. */
export function excerptAround(text: string, terms: string[], radius = 70): string {
  if (!text) return ''
  const lower = text.toLowerCase()
  let idx = -1
  for (const t of terms) {
    if (!t) continue
    const i = lower.indexOf(t.toLowerCase())
    if (i >= 0 && (idx === -1 || i < idx)) idx = i
  }
  if (idx === -1 || text.length <= radius * 2 + 30) {
    return text.length > radius * 2 + 30 ? text.slice(0, radius * 2 + 20).trimEnd() + '…' : text
  }
  const start = Math.max(0, idx - radius)
  const end = Math.min(text.length, idx + radius + terms[0].length)
  return (start > 0 ? '…' : '') + text.slice(start, end).trim() + (end < text.length ? '…' : '')
}

export interface HighlightSegment {
  text: string
  hit: boolean
}

/** Splits text into hit / non-hit segments for <mark> highlighting. Longest terms win. */
export function splitByTerms(text: string, terms: string[]): HighlightSegment[] {
  const clean = Array.from(new Set(terms.map((t) => t.trim()).filter((t) => t.length > 0))).sort((a, b) => b.length - a.length)
  if (clean.length === 0 || !text) return [{ text, hit: false }]
  const re = new RegExp(`(${clean.map(escapeRegExp).join('|')})`, 'gi')
  const out: HighlightSegment[] = []
  let last = 0
  let m: RegExpExecArray | null
  while ((m = re.exec(text)) !== null) {
    if (m.index > last) out.push({ text: text.slice(last, m.index), hit: false })
    out.push({ text: m[0], hit: true })
    last = m.index + m[0].length
    if (m[0].length === 0) re.lastIndex++
  }
  if (last < text.length) out.push({ text: text.slice(last), hit: false })
  return out
}

export function countWords(text: string): number {
  const plain = stripMarkdown(text)
  if (!plain) return 0
  return plain.split(/\s+/).filter(Boolean).length
}

export function titleOrUntitled(note: { title: string }): string {
  return note.title.trim() || 'Untitled'
}

export function clamp(n: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, n))
}

export function normaliseStatusValue(v: string): string {
  return v.toLowerCase().replace(/[\s_-]/g, '')
}
