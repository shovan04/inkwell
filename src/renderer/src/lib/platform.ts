import type { AppInfo } from '../types'

const LS_KEY = 'inkwell-data-v1'

/** True inside the Electron renderer where the preload bridge is available. */
export const isElectron = typeof window !== 'undefined' && typeof window.api !== 'undefined'

export function detectPlatform(): string {
  if (isElectron) return window.api.platform
  try {
    const p = navigator.platform.toLowerCase()
    return p.includes('mac') ? 'darwin' : p.includes('win') ? 'win32' : 'linux'
  } catch {
    return 'darwin'
  }
}

export const platform = {
  async loadData(): Promise<unknown | null> {
    if (isElectron) return window.api.loadData()
    try {
      const raw = localStorage.getItem(LS_KEY)
      return raw ? JSON.parse(raw) : null
    } catch {
      return null
    }
  },

  async saveData(payload: unknown): Promise<{ ok: boolean; error?: string }> {
    if (isElectron) return window.api.saveData(payload)
    try {
      localStorage.setItem(LS_KEY, JSON.stringify(payload))
      return { ok: true }
    } catch (err) {
      return { ok: false, error: String(err) }
    }
  },

  async getDataPath(): Promise<string> {
    if (isElectron) return window.api.getDataPath()
    return 'browser localStorage'
  },

  async openDataFolder(): Promise<void> {
    if (isElectron) await window.api.openDataFolder()
  },

  async exportFile(args: { defaultName: string; content: string; ext: string; label: string }): Promise<string | { error: string } | null> {
    if (isElectron) return window.api.exportFile(args)
    try {
      const blob = new Blob([args.content], { type: 'text/plain;charset=utf-8' })
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = args.defaultName
      a.click()
      URL.revokeObjectURL(url)
      return args.defaultName
    } catch (err) {
      return { error: String(err) }
    }
  },

  async exportBackup(args: { defaultName: string; content: string }): Promise<string | { error: string } | null> {
    if (isElectron) return window.api.exportBackup(args)
    return platform.exportFile({ ...args, ext: 'json', label: 'JSON' })
  },

  async importBackup(): Promise<{ ok: boolean; canceled?: boolean; path?: string; parsed?: unknown; error?: string }> {
    if (isElectron) return window.api.importBackup()
    return { ok: false, canceled: true }
  },

  async pickMarkdownFiles(): Promise<{ name: string; content: string }[]> {
    if (isElectron) return window.api.pickMarkdownFiles()
    return []
  },

  async openExternal(url: string): Promise<void> {
    if (isElectron) await window.api.openExternal(url)
    else window.open(url, '_blank', 'noopener,noreferrer')
  },

  async showItemInFolder(path: string): Promise<void> {
    if (isElectron) await window.api.showItemInFolder(path)
  },

  async setWindowAppearance(args: { bg: string; appearance: 'dark' | 'light' }): Promise<void> {
    if (isElectron) await window.api.setWindowAppearance(args)
  },

  async appInfo(): Promise<AppInfo> {
    if (isElectron) return window.api.appInfo()
    return { version: '1.0.0', electron: '—', chrome: '—', node: '—', platform: 'browser', dataDir: 'localStorage', packaged: false }
  },

  onMenuCommand(callback: (commandId: string) => void): () => void {
    if (isElectron) return window.api.onMenuCommand(callback)
    return () => {}
  }
}
