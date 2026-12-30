import { BUILTIN_TEMPLATES } from '../data/templates'
import type { Note, TemplateEntry } from '../types'
import { uid } from './id'
import { stripMarkdown } from './text'
import { strftime } from './time'

/**
 * Processes template text at note-creation time:
 * - strips `> # !Instructions`-style blockquotes (guidance for humans/AI agents)
 * - fills {{date}}, {{time}}, {{datetime}}, {{title}}, {% uuid %}
 * - fills {{ 'now' | date: '%Y-%m-%d' }} liquid-ish date placeholders
 */
export function processTemplateText(source: string, ctx: { title?: string; now?: Date } = {}): string {
  const now = ctx.now ?? new Date()

  // 1. Remove instruction blockquotes: a blockquote whose first line is `> # !Something`,
  //    together with the blockquote lines that follow it.
  const lines = source.replace(/\r\n/g, '\n').split('\n')
  const kept: string[] = []
  let skippingQuote = false
  for (const line of lines) {
    if (skippingQuote) {
      if (/^\s*>/.test(line)) continue
      skippingQuote = false
    }
    if (/^\s*>\s*#\s*!/.test(line)) {
      skippingQuote = true
      continue
    }
    kept.push(line)
  }
  let out = kept.join('\n')

  // 2. Dynamic values
  out = out.replace(/\{\{\s*'now'\s*\|\s*date:\s*['"]([^'"]+)['"]\s*\}\}/g, (_m, fmt: string) => strftime(now, fmt))
  out = out.replace(/\{\{\s*date\s*\}\}/g, strftime(now, '%Y-%m-%d'))
  out = out.replace(/\{\{\s*time\s*\}\}/g, strftime(now, '%H:%M'))
  out = out.replace(/\{\{\s*datetime\s*\}\}/g, strftime(now, '%Y-%m-%d %H:%M'))
  out = out.replace(/\{\{\s*title\s*\}\}/g, ctx.title ?? '')
  out = out.replace(/\{%\s*uuid\s*%\}/g, () => uid())

  return out.replace(/^\n+/, '')
}

export function customTemplateToEntry(note: Note): TemplateEntry {
  return {
    key: `custom:${note.id}`,
    kind: 'custom',
    id: note.id,
    noteId: note.id,
    name: note.title.trim() || 'Untitled template',
    category: 'Custom',
    description: stripMarkdown(note.body).slice(0, 120),
    tags: note.tags,
    status: note.status,
    body: note.body
  }
}

export function builtinToEntry(t: (typeof BUILTIN_TEMPLATES)[number]): TemplateEntry {
  return {
    key: `builtin:${t.id}`,
    kind: 'builtin',
    id: t.id,
    name: t.name,
    category: t.category,
    description: t.description,
    tags: t.tags,
    status: t.status,
    body: t.body
  }
}

/** Custom templates first, then built-ins in their authored order. */
export function listAllTemplates(notes: Note[]): TemplateEntry[] {
  const custom = notes
    .filter((n) => n.isTemplate && !n.deletedAt)
    .sort((a, b) => a.title.localeCompare(b.title))
    .map(customTemplateToEntry)
  return [...custom, ...BUILTIN_TEMPLATES.map(builtinToEntry)]
}

export function findTemplate(entries: TemplateEntry[], key: string): TemplateEntry | undefined {
  return entries.find((e) => e.key === key)
}

export interface TemplateGroup {
  category: string
  templates: TemplateEntry[]
}

export function groupTemplates(entries: TemplateEntry[], categories: string[]): TemplateGroup[] {
  const order = ['Custom', ...categories]
  const groups: TemplateGroup[] = []
  for (const cat of order) {
    const items = entries.filter((e) => e.category === cat)
    if (items.length > 0) groups.push({ category: cat, templates: items })
  }
  // Any unexpected categories go last.
  const known = new Set(order)
  const rest = entries.filter((e) => !known.has(e.category))
  if (rest.length > 0) groups.push({ category: 'More', templates: rest })
  return groups
}
