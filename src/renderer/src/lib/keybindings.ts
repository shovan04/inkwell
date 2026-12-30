import { useStore } from '../store/useStore'
import { visibleNotes } from '../store/selectors'
import { getActiveEditorView } from './editorBridge'
import { runCommand } from './commands'
import { BINDINGS, isMacPlatform, type KeyBindingDef } from './shortcuts'
import { clamp } from './text'

/** True for inputs, textareas, selects, contenteditable and CodeMirror. */
export function isTextEditableTarget(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null
  if (!el || typeof el.closest !== 'function') return false
  if (el.closest('.cm-editor')) return true
  const tag = el.tagName
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || el.isContentEditable
}

function moveListSelection(direction: 1 | -1): void {
  const s = useStore.getState()
  if (s.palette.open || s.dialog || s.templatePicker.open || s.noteLinkPicker || s.menu) return
  if (s.settingsOpen || s.view.type === 'templates') return
  const list = visibleNotes(s)
  if (list.length === 0) return
  const idx = list.findIndex((n) => n.id === s.selectedNoteId)
  const nextIdx = idx === -1 ? 0 : clamp(idx + direction, 0, list.length - 1)
  const next = list[nextIdx]
  if (!next) return
  if (next.id !== s.selectedNoteId || s.selectedIds.length !== 1) s.selectNote(next.id)
  requestAnimationFrame(() => {
    const el = document.querySelector(`[data-note-id="${CSS.escape(next.id)}"]`)
    el?.scrollIntoView({ block: 'nearest' })
  })
}

function matchBinding(e: KeyboardEvent, isMac: boolean): KeyBindingDef | undefined {
  const family = isMac ? 'mac' : 'other'
  const mod = isMac ? e.metaKey : e.ctrlKey
  // A combination that holds the "other" primary modifier (e.g. Ctrl+Cmd+K) never matches.
  if (isMac && e.ctrlKey) return undefined
  if (!isMac && e.metaKey) return undefined
  for (const b of BINDINGS) {
    if (b.platform && b.platform !== family) continue
    if (b.code !== e.code) continue
    if (Boolean(b.mod) !== mod || Boolean(b.alt) !== e.altKey || Boolean(b.shift) !== e.shiftKey) continue
    return b
  }
  return undefined
}

/**
 * Installs the app-wide shortcut handler in the capture phase so it runs before CodeMirror's
 * own keymap. Returning without preventDefault lets native editing keys (undo, select word,
 * Cmd+Backspace while typing, …) reach the focused editor untouched.
 */
export function installKeybindings(): () => void {
  const handler = (e: KeyboardEvent): void => {
    if (e.isComposing || e.keyCode === 229) return
    const state = useStore.getState()
    if (!state.loaded) return
    const isMac = isMacPlatform()
    const target = e.target as HTMLElement | null
    const inEditor = Boolean(target?.closest?.('.cm-editor'))
    const inEditable = isTextEditableTarget(target)
    const overlayOpen = state.palette.open || state.templatePicker.open || Boolean(state.dialog) || Boolean(state.noteLinkPicker)

    const binding = matchBinding(e, isMac)

    if (!binding) {
      if (e.key === 'Escape' && !e.metaKey && !e.ctrlKey && !e.altKey) {
        if (overlayOpen || state.menu) return // handled by the overlay itself
        if (state.settingsOpen) {
          e.preventDefault()
          state.closeSettings()
          return
        }
        if (state.distractionFree) {
          e.preventDefault()
          state.toggleDistractionFree()
          return
        }
        if (state.selectedIds.length > 1) {
          e.preventDefault()
          state.clearSelection()
        }
        return
      }
      if (
        !inEditable &&
        !overlayOpen &&
        !state.menu &&
        !e.metaKey &&
        !e.ctrlKey &&
        !e.altKey &&
        !e.shiftKey &&
        (e.key === 'ArrowDown' || e.key === 'ArrowUp')
      ) {
        if (state.settingsOpen || state.view.type === 'templates') return
        e.preventDefault()
        moveListSelection(e.key === 'ArrowDown' ? 1 : -1)
      }
      return
    }

    // ---- Mod+K toggles Telescope even while it is open ----
    if (binding.id === 'nav:palette') {
      if (state.palette.open) {
        e.preventDefault()
        e.stopPropagation()
        state.closePalette()
        return
      }
      if (state.templatePicker.open || state.dialog || state.noteLinkPicker) return
      e.preventDefault()
      e.stopPropagation()
      state.openPalette()
      return
    }
    if (binding.id === 'note:template-picker' && state.templatePicker.open) {
      e.preventDefault()
      e.stopPropagation()
      state.closeTemplatePicker()
      return
    }

    if (overlayOpen) return

    if (state.menu) {
      if (binding.where !== 'always') return
      state.closeMenu()
    }

    if (binding.where === 'editor') {
      if (!inEditor || !getActiveEditorView()) return
    } else if (binding.where === 'notEditable') {
      if (inEditable) return
      if (state.settingsOpen) return
    }

    // Guard against shortcuts firing on disabled commands (e.g. Backspace in trash view on an empty list).
    e.preventDefault()
    e.stopPropagation()
    runCommand(binding.id)
  }

  window.addEventListener('keydown', handler, true)
  return () => window.removeEventListener('keydown', handler, true)
}
