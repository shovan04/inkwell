export const NOTE_LINK_PREFIX = 'inkwell://note/'

export function noteLinkUrl(id: string): string {
  return NOTE_LINK_PREFIX + id
}

export interface ParsedNoteHref {
  id: string
  anchor: string | null
}

/** Accepts `inkwell://note/<id>[#anchor]` and the shorter `note://<id>[#anchor]` used inside notes. */
export function parseNoteHref(href: string): ParsedNoteHref | null {
  let rest: string | null = null
  if (href.startsWith(NOTE_LINK_PREFIX)) rest = href.slice(NOTE_LINK_PREFIX.length)
  else if (href.startsWith('note://')) rest = href.slice('note://'.length)
  if (rest === null) return null
  const hash = rest.indexOf('#')
  const rawId = hash === -1 ? rest : rest.slice(0, hash)
  if (!rawId) return null
  let anchor: string | null = hash === -1 ? null : rest.slice(hash + 1)
  if (anchor !== null) {
    try {
      anchor = decodeURIComponent(anchor)
    } catch {
      /* keep raw */
    }
  }
  return { id: decodeURIComponent(rawId), anchor }
}
