import type { TOCItem } from '../types'
import { stripFrontmatter } from './text'

/** Extracts headings and task items from Markdown, ignoring fenced code blocks. */
export function extractTOC(body: string): TOCItem[] {
  const src = stripFrontmatter(body).replace(/\r\n/g, '\n')
  const lines = src.split('\n')
  const items: TOCItem[] = []
  let fence: string | null = null

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const fenceMatch = line.match(/^\s{0,3}(```+|~~~+)/)
    if (fenceMatch) {
      if (fence === null) fence = fenceMatch[1][0]
      else if (fenceMatch[1][0] === fence) fence = null
      continue
    }
    if (fence) continue

    const h = line.match(/^(#{1,6})\s+(.+?)\s*#*\s*$/)
    if (h) {
      const text = h[2].replace(/[*_`~]/g, '').trim()
      items.push({ line: i + 1, level: h[1].length, text, kind: 'heading' })
      continue
    }
    const task = line.match(/^\s*[-*+]\s+\[([ xX])\]\s+(.*)$/)
    if (task) {
      items.push({ line: i + 1, level: 7, text: task[2].trim(), kind: 'task', checked: task[1] !== ' ' })
    }
  }
  return items
}

export function slugifyHeading(text: string): string {
  const plain = text
    .replace(/[*_`~[\]]/g, '')
    .replace(/\(([^)]*)\)/g, '')
    .trim()
    .toLowerCase()
  const slug = plain
    .replace(/[^\p{L}\p{N}\s-]/gu, '')
    .replace(/\s+/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '')
  return slug || 'section'
}
