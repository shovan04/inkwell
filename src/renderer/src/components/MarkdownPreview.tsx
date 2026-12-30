import { useEffect, useMemo, useRef, type ReactNode } from 'react'
import { useStore } from '../store/useStore'
import { getTheme } from '../data/themes'
import { resolveWikiLinkFromStore } from '../lib/actions'
import { getActiveEditorView, revealLine } from '../lib/editorBridge'
import { renderMarkdown, escapeHtml } from '../lib/markdown'
import { platform } from '../lib/platform'
import { slugifyHeading, extractTOC } from '../lib/toc'
import { copyText } from '../lib/actions'
import { cx } from './ui'

let mermaidSeq = 0

/** Flips the n-th (0-based) task checkbox marker in a Markdown document, skipping fenced code blocks. */
export function toggleTaskAtIndex(noteId: string, taskIndex: number): void {
  const s = useStore.getState()
  const note = s.notes.find((n) => n.id === noteId)
  if (!note) return
  const lines = note.body.replace(/\r\n/g, '\n').split('\n')
  let fence: string | null = null
  let count = -1
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const fenceMatch = line.match(/^\s{0,3}(```+|~~~+)/)
    if (fenceMatch) {
      const ch = fenceMatch[1][0]
      if (fence === null) fence = ch
      else if (fence === ch) fence = null
      continue
    }
    if (fence) continue
    const m = line.match(/^(\s*[-*+]\s+\[)([ xX])(\]\s+.*)$/)
    if (!m) continue
    count += 1
    if (count === taskIndex) {
      lines[i] = `${m[1]}${m[2] === ' ' ? 'x' : ' '}${m[3]}`
      s.updateNote(noteId, { body: lines.join('\n') })
      return
    }
  }
}

function openNoteLink(targetId: string, anchor: string | null): void {
  const s = useStore.getState()
  const target = s.notes.find((n) => n.id === targetId)
  if (!target) {
    s.pushToast('The linked note no longer exists', { kind: 'error' })
    return
  }
  s.selectNote(targetId)
  if (!anchor) return

  const jump = (): void => {
    const view = getActiveEditorView()
    const lineMatch = anchor.match(/^L(\d+)(?:-L?(\d+))?$/i)
    if (lineMatch && view) {
      revealLine(Number(lineMatch[1]))
      return
    }
    const slug = anchor.toLowerCase()
    const cur = useStore.getState()
    const note = cur.notes.find((n) => n.id === targetId)
    if (view && note) {
      const headings = extractTOC(note.body).filter((i) => i.kind === 'heading')
      const seen = new Map<string, number>()
      for (const item of headings) {
        const base = slugifyHeading(item.text)
        const n = seen.get(base) ?? 0
        seen.set(base, n + 1)
        const id = n === 0 ? base : `${base}-${n}`
        if (id === slug) {
          revealLine(item.line)
          return
        }
      }
    }
    const md = document.querySelector<HTMLElement>(`.markdown-body [id="${CSS.escape(slug)}"]`)
    md?.scrollIntoView({ block: 'start', behavior: 'smooth' })
  }
  // Two frames give React time to mount/update the target note's editor and register it.
  requestAnimationFrame(() => requestAnimationFrame(jump))
}

function scrollToAnchor(root: HTMLElement, anchor: string): void {
  const decoded = (() => {
    try {
      return decodeURIComponent(anchor)
    } catch {
      return anchor
    }
  })()
  const el = root.querySelector<HTMLElement>(`[id="${CSS.escape(decoded)}"]`)
  if (el) {
    el.scrollIntoView({ block: 'start', behavior: 'smooth' })
    return
  }
  // In edit mode there may be no preview DOM: resolve the slug to a heading line and jump there.
  const notes = useStore.getState().notes
  const id = document.querySelector<HTMLElement>('.note-editor')?.getAttribute('data-note-id')
  const note = notes.find((n) => n.id === id)
  if (note) {
    const headings = extractTOC(note.body).filter((i) => i.kind === 'heading')
    const seen = new Map<string, number>()
    for (const item of headings) {
      const base = slugifyHeading(item.text)
      const n = seen.get(base) ?? 0
      seen.set(base, n + 1)
      const candidate = n === 0 ? base : `${base}-${n}`
      if (candidate === decoded.toLowerCase() && revealLine(item.line)) return
    }
  }
}

export interface MarkdownPreviewProps {
  body: string
  /** Note that owns this body; enables interactive task checkboxes and jump targets. */
  noteId?: string
  interactive?: boolean
  className?: string
}

/**
 * Renders Markdown with markdown-it (KaTeX, task lists, highlighted code, note links),
 * turns ```mermaid fences into diagrams, and handles clicks on links, checkboxes and copy buttons.
 */
export function MarkdownPreview({ body, noteId, interactive = true, className }: MarkdownPreviewProps): ReactNode {
  const containerRef = useRef<HTMLDivElement>(null)
  const themeId = useStore((s) => s.settings.themeId)
  const appearance = getTheme(themeId).appearance

  const html = useMemo(() => renderMarkdown(body, { resolveWikiLink: resolveWikiLinkFromStore }), [body])
  const htmlProp = useMemo(() => ({ __html: html }), [html])
  const hasMermaid = html.includes('class="mermaid-block"')

  useEffect(() => {
    if (!hasMermaid) return
    const root = containerRef.current
    if (!root) return
    const blocks = Array.from(root.querySelectorAll<HTMLElement>('.mermaid-block[data-mermaid]'))
    if (blocks.length === 0) return
    let cancelled = false

    void (async () => {
      let mermaid: (typeof import('mermaid'))['default']
      try {
        const mod = await import('mermaid')
        mermaid = mod.default
      } catch (err) {
        console.error('[inkwell] failed to load mermaid', err)
        return
      }
      if (cancelled) return
      try {
        mermaid.initialize({
          startOnLoad: false,
          securityLevel: 'strict',
          theme: appearance === 'dark' ? 'dark' : 'default',
          fontFamily: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", sans-serif',
          suppressErrorRendering: true
        })
      } catch (err) {
        console.warn('[inkwell] mermaid initialize failed', err)
      }

      for (const block of blocks) {
        if (cancelled || !block.isConnected) continue
        const encoded = block.getAttribute('data-mermaid') ?? ''
        let code = encoded
        try {
          code = decodeURIComponent(encoded)
        } catch {
          /* keep encoded */
        }
        const id = `inkwell-mermaid-${++mermaidSeq}`
        try {
          const result = await mermaid.render(id, code)
          if (cancelled || !block.isConnected) continue
          block.innerHTML = result.svg
          block.classList.add('is-rendered')
          block.classList.remove('is-error')
        } catch (err) {
          console.warn('[inkwell] mermaid render failed', err)
          if (!cancelled && block.isConnected) {
            block.innerHTML = `<pre class="mermaid-fallback">${escapeHtml(code)}</pre>`
            block.classList.add('is-error')
            block.classList.remove('is-rendered')
          }
        } finally {
          for (const leftover of [id, `d${id}`]) {
            const node = document.getElementById(leftover)
            if (node && !node.closest('.mermaid-block')) node.remove()
          }
        }
      }
    })()

    return () => {
      cancelled = true
    }
  }, [html, hasMermaid, appearance])

  const handleClick = (e: React.MouseEvent<HTMLDivElement>): void => {
    const root = containerRef.current
    if (!root) return
    const target = e.target as HTMLElement

    const copyBtn = target.closest<HTMLElement>('[data-copy-code]')
    if (copyBtn && root.contains(copyBtn)) {
      e.preventDefault()
      const codeEl = copyBtn.closest('.code-block')?.querySelector('pre code')
      const text = codeEl?.textContent ?? ''
      void copyText(text).then((ok) => {
        copyBtn.textContent = ok ? 'Copied!' : 'Copy failed'
        copyBtn.classList.toggle('is-copied', ok)
        window.setTimeout(() => {
          if (copyBtn.isConnected) {
            copyBtn.textContent = 'Copy'
            copyBtn.classList.remove('is-copied')
          }
        }, 1400)
      })
      return
    }

    if (target instanceof HTMLInputElement && target.classList.contains('task-list-item-checkbox')) {
      e.preventDefault()
      if (!interactive || !noteId) return
      const boxes = Array.from(root.querySelectorAll<HTMLInputElement>('input.task-list-item-checkbox'))
      const idx = boxes.indexOf(target)
      if (idx >= 0) toggleTaskAtIndex(noteId, idx)
      return
    }

    const anchor = target.closest<HTMLAnchorElement>('a')
    if (!anchor || !root.contains(anchor)) return
    const linkedId = anchor.getAttribute('data-note-id')
    if (linkedId) {
      e.preventDefault()
      openNoteLink(linkedId, anchor.getAttribute('data-anchor'))
      return
    }
    const href = anchor.getAttribute('href') ?? ''
    if (href.startsWith('#')) {
      e.preventDefault()
      scrollToAnchor(root, href.slice(1))
      return
    }
    if (/^(https?:|mailto:)/i.test(href)) {
      e.preventDefault()
      void platform.openExternal(href)
    }
  }

  const empty = body.trim().length === 0

  return (
    <div className={cx('markdown-body-wrap', className)}>
      {empty ? (
        <div className="preview-empty">
          <div className="preview-empty-title">Nothing to preview yet</div>
          <div className="preview-empty-text">Start writing Markdown and the rendered preview will appear here.</div>
        </div>
      ) : (
        <div
          ref={containerRef}
          className={cx('markdown-body', !interactive && 'is-readonly')}
          onClick={handleClick}
          dangerouslySetInnerHTML={htmlProp}
        />
      )}
    </div>
  )
}
