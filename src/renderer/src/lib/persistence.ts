import { useStore } from '../store/useStore'
import { platform } from './platform'

const DEBOUNCE_MS = 300

let timer: number | null = null
let flushing: Promise<void> | null = null
let dirtyWhileFlushing = false

function snapshot() {
  const s = useStore.getState()
  return {
    version: 1,
    savedAt: Date.now(),
    data: { notebooks: s.notebooks, tags: s.tags, notes: s.notes, settings: s.settings }
  }
}

async function flush(): Promise<void> {
  const s = useStore.getState()
  if (!s.loaded) return
  if (flushing) {
    dirtyWhileFlushing = true
    return flushing
  }
  useStore.getState().setSaveState('saving')
  const payload = snapshot()
  flushing = (async () => {
    try {
      const res = await platform.saveData(payload)
      if (res && res.ok) useStore.getState().setSaveState('saved', Date.now())
      else useStore.getState().setSaveState('error')
    } catch {
      useStore.getState().setSaveState('error')
    } finally {
      flushing = null
      if (dirtyWhileFlushing) {
        dirtyWhileFlushing = false
        schedule()
      }
    }
  })()
  return flushing
}

function schedule(): void {
  if (timer !== null) window.clearTimeout(timer)
  timer = window.setTimeout(() => {
    timer = null
    void flush()
  }, DEBOUNCE_MS)
}

/** Writes immediately, cancelling any pending debounce. Used by Cmd+S and "save before quit" paths. */
export async function saveNow(): Promise<void> {
  if (timer !== null) {
    window.clearTimeout(timer)
    timer = null
  }
  await flush()
}

export function hasPendingSave(): boolean {
  return timer !== null
}

/**
 * Loads the workspace once, then mirrors every persisted-data change to disk (debounced).
 * UI-only state changes never trigger a write because the data slices keep their identity.
 */
export function initPersistence(): () => void {
  const unsubscribe = useStore.subscribe((state, prev) => {
    if (!state.loaded) return
    const dataChanged =
      state.notebooks !== prev.notebooks || state.tags !== prev.tags || state.notes !== prev.notes || state.settings !== prev.settings
    if (!dataChanged) return
    schedule()
  })

  const onBeforeUnload = (): void => {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
      void flush()
    }
  }
  const onBlur = (): void => {
    if (timer !== null) void saveNow()
  }
  window.addEventListener('beforeunload', onBeforeUnload)
  window.addEventListener('blur', onBlur)

  let cancelled = false
  void (async () => {
    let raw: unknown = null
    try {
      raw = await platform.loadData()
    } catch (err) {
      console.error('[inkwell] failed to load data', err)
    }
    if (cancelled) return
    useStore.getState().hydrate(raw)
  })()

  return () => {
    cancelled = true
    unsubscribe()
    window.removeEventListener('beforeunload', onBeforeUnload)
    window.removeEventListener('blur', onBlur)
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }
  }
}
