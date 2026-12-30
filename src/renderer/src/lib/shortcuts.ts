/**
 * Single source of truth for keyboard shortcuts.
 *
 * Bindings are matched against `KeyboardEvent.code` (layout independent for letters/digits,
 * immune to the macOS Option-composition quirk) plus exact modifier state. The native menu
 * only *displays* accelerators (`registerAccelerator: false`); the renderer decides whether a
 * key press applies in the current context, so e.g. Cmd+Backspace deletes a character while
 * typing but trashes the selected note when the note list has focus.
 */

export type BindingWhere =
  /** Works everywhere, including inside inputs and the editor. */
  | 'always'
  /** Only while focus is inside a CodeMirror editor. */
  | 'editor'
  /** Only when focus is NOT in an input, textarea, contenteditable or the editor. */
  | 'notEditable'

export interface KeyBindingDef {
  id: string
  /** KeyboardEvent.code, e.g. "KeyN", "Digit1", "Comma", "ArrowLeft". */
  code: string
  mod?: boolean
  shift?: boolean
  alt?: boolean
  where: BindingWhere
  /** Restrict the binding to macOS or to Windows/Linux. */
  platform?: 'mac' | 'other'
}

export const BINDINGS: KeyBindingDef[] = [
  // ---------- Global: always active ----------
  { id: 'note:new', code: 'KeyN', mod: true, where: 'always' },
  { id: 'app:new-notebook', code: 'KeyN', mod: true, shift: true, where: 'always' },
  { id: 'nav:palette', code: 'KeyK', mod: true, where: 'always' },
  { id: 'note:template-picker', code: 'KeyT', mod: true, where: 'always' },
  { id: 'prefs:open', code: 'Comma', mod: true, where: 'always' },
  { id: 'nav:toggle-sidebar', code: 'Slash', mod: true, where: 'always' },
  { id: 'nav:distraction-free', code: 'KeyD', mod: true, shift: true, where: 'always' },
  { id: 'view:toggle-appearance', code: 'KeyT', mod: true, alt: true, where: 'always' },
  { id: 'nav:all-notes', code: 'Digit1', mod: true, where: 'always' },
  { id: 'nav:templates', code: 'Digit2', mod: true, where: 'always' },
  { id: 'nav:trash', code: 'Digit3', mod: true, where: 'always' },
  { id: 'search:focus', code: 'KeyF', mod: true, shift: true, where: 'always' },
  { id: 'search:global', code: 'KeyF', mod: true, shift: true, alt: true, where: 'always' },
  { id: 'view:toggle-preview', code: 'KeyE', mod: true, where: 'always' },
  { id: 'view:split', code: 'KeyP', mod: true, where: 'always' },
  { id: 'app:save', code: 'KeyS', mod: true, where: 'always' },
  { id: 'note:copy-link', code: 'KeyL', mod: true, alt: true, where: 'always' },

  // ---------- Editor formatting: only while the CodeMirror editor has focus ----------
  { id: 'editor:bold', code: 'KeyB', mod: true, where: 'editor' },
  { id: 'editor:italic', code: 'KeyI', mod: true, where: 'editor' },
  { id: 'editor:strike', code: 'KeyX', mod: true, shift: true, where: 'editor' },
  { id: 'editor:code', code: 'KeyC', mod: true, shift: true, where: 'editor' },
  { id: 'editor:codeblock', code: 'KeyC', mod: true, alt: true, where: 'editor' },
  { id: 'editor:link', code: 'KeyK', mod: true, shift: true, where: 'editor' },
  { id: 'editor:h1', code: 'Digit1', mod: true, alt: true, where: 'editor' },
  { id: 'editor:h2', code: 'Digit2', mod: true, alt: true, where: 'editor' },
  { id: 'editor:h3', code: 'Digit3', mod: true, alt: true, where: 'editor' },
  { id: 'editor:h4', code: 'Digit4', mod: true, alt: true, where: 'editor' },
  { id: 'editor:ul', code: 'Digit8', mod: true, shift: true, where: 'editor' },
  { id: 'editor:ol', code: 'Digit7', mod: true, shift: true, where: 'editor' },
  { id: 'editor:task', code: 'Digit9', mod: true, shift: true, where: 'editor' },
  { id: 'editor:quote', code: 'Period', mod: true, shift: true, where: 'editor' },

  // ---------- Note list / browsing: only when not typing ----------
  { id: 'note:pin', code: 'KeyP', mod: true, shift: true, where: 'notEditable' },
  { id: 'note:duplicate', code: 'KeyD', mod: true, where: 'notEditable' },
  { id: 'note:trash', code: 'Backspace', mod: true, where: 'notEditable' },
  { id: 'note:select-all', code: 'KeyA', mod: true, where: 'notEditable' },
  { id: 'nav:back', code: 'ArrowLeft', mod: true, where: 'notEditable', platform: 'mac' },
  { id: 'nav:back', code: 'ArrowLeft', alt: true, where: 'notEditable', platform: 'other' },
  { id: 'nav:forward', code: 'ArrowRight', mod: true, where: 'notEditable', platform: 'mac' },
  { id: 'nav:forward', code: 'ArrowRight', alt: true, where: 'notEditable', platform: 'other' }
]

const KEY_LABELS: Record<string, string> = {
  ArrowLeft: '←',
  ArrowRight: '→',
  ArrowUp: '↑',
  ArrowDown: '↓',
  Backspace: '⌫',
  Delete: '⌦',
  Enter: '↵',
  Escape: 'esc',
  Tab: '⇥',
  Space: 'Space',
  Comma: ',',
  Period: '.',
  Slash: '/',
  Backslash: '\\',
  BracketLeft: '[',
  BracketRight: ']',
  Backquote: '`',
  Minus: '-',
  Equal: '=',
  Semicolon: ';',
  Quote: "'"
}

export function codeLabel(code: string): string {
  if (code.startsWith('Key')) return code.slice(3)
  if (code.startsWith('Digit')) return code.slice(5)
  return KEY_LABELS[code] ?? code
}

export function isMacPlatform(): boolean {
  if (typeof navigator === 'undefined') return true
  const p = (navigator.platform || '').toLowerCase()
  if (p.includes('mac')) return true
  if (p.includes('win') || p.includes('linux')) return false
  return /mac/i.test(navigator.userAgent)
}

/** "Mod+Shift+K" style serialization, used as a map key for global handlers. */
export function bindingSignature(b: Pick<KeyBindingDef, 'code' | 'mod' | 'shift' | 'alt'>): string {
  return `${b.mod ? 'M' : ''}${b.alt ? 'A' : ''}${b.shift ? 'S' : ''}-${b.code}`
}

/** Human-readable shortcut label, e.g. "⌥⇧⌘F" on macOS or "Ctrl+Alt+Shift+F" elsewhere. */
export function formatBinding(b: Pick<KeyBindingDef, 'code' | 'mod' | 'shift' | 'alt'>, isMac = isMacPlatform()): string {
  const key = codeLabel(b.code)
  if (isMac) {
    return `${b.alt ? '⌥' : ''}${b.shift ? '⇧' : ''}${b.mod ? '⌘' : ''}${b.alt || b.shift || b.mod ? (key.length === 1 ? key.toUpperCase() : key) : key}`
  }
  const parts: string[] = []
  if (b.mod) parts.push('Ctrl')
  if (b.alt) parts.push('Alt')
  if (b.shift) parts.push('Shift')
  const last = key.length === 1 ? key.toUpperCase() : key
  return parts.length ? `${parts.join('+')}+${last}` : last
}

/** Platform-appropriate binding for a command, if it has one. */
export function bindingForCommand(id: string, isMac = isMacPlatform()): KeyBindingDef | undefined {
  const family = isMac ? 'mac' : 'other'
  return BINDINGS.find((b) => b.id === id && (!b.platform || b.platform === family))
}

export function shortcutLabel(id: string, isMac = isMacPlatform()): string | undefined {
  const b = bindingForCommand(id, isMac)
  return b ? formatBinding(b, isMac) : undefined
}

const CODE_ALIASES: Record<string, string> = {
  ',': 'Comma',
  '.': 'Period',
  '/': 'Slash',
  '[': 'BracketLeft',
  ']': 'BracketRight',
  '`': 'Backquote',
  '-': 'Minus',
  '=': 'Equal',
  ';': 'Semicolon',
  "'": 'Quote',
  '\\': 'Backslash',
  Space: 'Space',
  Escape: 'Escape',
  Esc: 'Escape',
  Enter: 'Enter',
  Return: 'Enter',
  Tab: 'Tab',
  Backspace: 'Backspace',
  Delete: 'Delete',
  ArrowUp: 'ArrowUp',
  ArrowDown: 'ArrowDown',
  ArrowLeft: 'ArrowLeft',
  ArrowRight: 'ArrowRight',
  Up: 'ArrowUp',
  Down: 'ArrowDown',
  Left: 'ArrowLeft',
  Right: 'ArrowRight'
}

/** Formats declarative key names such as "Mod+K", "Shift+Enter", "ArrowDown" for docs & hints. */
export function formatKeyCombo(combo: string, isMac = isMacPlatform()): string {
  const tokens = combo.split('+').map((t) => t.trim()).filter(Boolean)
  let mod = false
  let alt = false
  let shift = false
  let code = ''
  for (const token of tokens) {
    const t = token.toLowerCase()
    if (t === 'mod' || t === 'cmd' || t === 'command' || t === 'ctrl' || t === 'control') mod = true
    else if (t === 'alt' || t === 'option' || t === 'opt') alt = true
    else if (t === 'shift') shift = true
    else code = CODE_ALIASES[token] ?? CODE_ALIASES[token[0]?.toUpperCase() + token.slice(1)] ?? (token.length === 1 ? `Key${token.toUpperCase()}` : token)
  }
  return formatBinding({ code, mod, alt, shift }, isMac)
}
