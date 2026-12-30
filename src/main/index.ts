import { app, BrowserWindow, dialog, ipcMain, nativeTheme, shell } from 'electron'
import { existsSync, mkdirSync, readFileSync, writeFileSync, renameSync, copyFileSync } from 'fs'
import { join } from 'path'
import { buildMenu } from './menu'

app.setName('Inkwell')

const isDev = !app.isPackaged && !!process.env['ELECTRON_RENDERER_URL']
let mainWindow: BrowserWindow | null = null
let backupSavedThisSession = false

function dataDir(): string {
  return process.env['INKWELL_USER_DATA'] || app.getPath('userData')
}

function dataFile(): string {
  return join(dataDir(), 'data.json')
}

function ensureDataDir(): void {
  const dir = dataDir()
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true })
}

function readDataFile(path: string): unknown | null {
  try {
    if (!existsSync(path)) return null
    const raw = readFileSync(path, 'utf-8')
    if (!raw.trim()) return null
    return JSON.parse(raw)
  } catch (err) {
    console.error('[inkwell] failed to read', path, err)
    return null
  }
}

function sendCommand(commandId: string): void {
  if (mainWindow && !mainWindow.isDestroyed()) {
    mainWindow.webContents.send('menu:command', commandId)
  }
}

function createWindow(): void {
  const isMac = process.platform === 'darwin'
  const win = new BrowserWindow({
    width: 1360,
    height: 880,
    minWidth: 1000,
    minHeight: 640,
    show: false,
    backgroundColor: '#1b1d26',
    title: 'Inkwell',
    titleBarStyle: isMac ? 'hiddenInset' : 'default',
    trafficLightPosition: isMac ? { x: 16, y: 17 } : undefined,
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'),
      sandbox: false,
      contextIsolation: true,
      nodeIntegration: false,
      spellcheck: true
    }
  })

  mainWindow = win

  win.on('ready-to-show', () => {
    win.show()
  })

  // Open external links in the default browser, never in the app window.
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//i.test(url)) shell.openExternal(url)
    return { action: 'deny' }
  })
  win.webContents.on('will-navigate', (event, url) => {
    const current = win.webContents.getURL()
    if (url !== current) {
      event.preventDefault()
      if (/^https?:\/\//i.test(url)) shell.openExternal(url)
    }
  })

  if (isDev && process.env['ELECTRON_RENDERER_URL']) {
    win.loadURL(process.env['ELECTRON_RENDERER_URL'])
  } else {
    win.loadFile(join(__dirname, '../renderer/index.html'))
  }

  win.on('closed', () => {
    if (mainWindow === win) mainWindow = null
  })
}

function registerIpc(): void {
  ipcMain.handle('data:load', () => {
    const main = readDataFile(dataFile())
    if (main) return main
    const backup = readDataFile(join(dataDir(), 'data.backup.json'))
    if (backup) {
      console.warn('[inkwell] main data file missing or unreadable, using backup')
      return backup
    }
    return null
  })

  ipcMain.handle('data:save', (_event, payload: unknown) => {
    try {
      ensureDataDir()
      const file = dataFile()
      if (!backupSavedThisSession && existsSync(file)) {
        try {
          copyFileSync(file, join(dataDir(), 'data.backup.json'))
        } catch {
          /* non-fatal */
        }
        backupSavedThisSession = true
      }
      const tmp = file + '.tmp'
      writeFileSync(tmp, JSON.stringify(payload), 'utf-8')
      renameSync(tmp, file)
      return { ok: true }
    } catch (err) {
      console.error('[inkwell] save failed', err)
      return { ok: false, error: String(err) }
    }
  })

  ipcMain.handle('data:path', () => dataDir())

  ipcMain.handle('data:open-folder', async () => {
    ensureDataDir()
    await shell.openPath(dataDir())
  })

  ipcMain.handle('file:export', async (_event, args: { defaultName: string; content: string; ext: string; label: string }) => {
    if (!mainWindow) return null
    const result = await dialog.showSaveDialog(mainWindow, {
      title: 'Export',
      defaultPath: join(app.getPath('documents'), args.defaultName),
      filters: [{ name: args.label, extensions: [args.ext] }]
    })
    if (result.canceled || !result.filePath) return null
    try {
      writeFileSync(result.filePath, args.content, 'utf-8')
      return result.filePath
    } catch (err) {
      return { error: String(err) }
    }
  })

  ipcMain.handle('backup:export', async (_event, args: { defaultName: string; content: string }) => {
    if (!mainWindow) return null
    const result = await dialog.showSaveDialog(mainWindow, {
      title: 'Export backup',
      defaultPath: join(app.getPath('documents'), args.defaultName),
      filters: [{ name: 'Inkwell Backup', extensions: ['json'] }]
    })
    if (result.canceled || !result.filePath) return null
    try {
      writeFileSync(result.filePath, args.content, 'utf-8')
      return result.filePath
    } catch (err) {
      return { error: String(err) }
    }
  })

  ipcMain.handle('backup:import', async () => {
    if (!mainWindow) return { ok: false, canceled: true }
    const result = await dialog.showOpenDialog(mainWindow, {
      title: 'Import backup',
      properties: ['openFile'],
      filters: [{ name: 'Inkwell Backup', extensions: ['json'] }]
    })
    if (result.canceled || !result.filePaths[0]) return { ok: false, canceled: true }
    try {
      const raw = readFileSync(result.filePaths[0], 'utf-8')
      const parsed = JSON.parse(raw)
      if (!parsed || typeof parsed !== 'object') return { ok: false, error: 'The file is not a valid backup.' }
      return { ok: true, path: result.filePaths[0], parsed }
    } catch (err) {
      return { ok: false, error: 'Could not read backup: ' + String(err) }
    }
  })

  ipcMain.handle('file:pick-markdown', async () => {
    if (!mainWindow) return []
    const result = await dialog.showOpenDialog(mainWindow, {
      title: 'Import Markdown files',
      properties: ['openFile', 'multiSelections'],
      filters: [{ name: 'Markdown', extensions: ['md', 'markdown', 'mdx', 'txt'] }]
    })
    if (result.canceled) return []
    const files: { name: string; content: string }[] = []
    for (const filePath of result.filePaths.slice(0, 300)) {
      try {
        files.push({ name: filePath.split('/').pop() || 'Untitled', content: readFileSync(filePath, 'utf-8') })
      } catch {
        /* skip unreadable file */
      }
    }
    return files
  })

  ipcMain.handle('shell:open-external', async (_event, url: string) => {
    if (typeof url === 'string' && /^(https?:|mailto:)/i.test(url)) {
      await shell.openExternal(url)
    }
  })

  ipcMain.handle('shell:show-item', (_event, filePath: string) => {
    if (typeof filePath === 'string' && filePath) shell.showItemInFolder(filePath)
  })

  ipcMain.handle('window:set-appearance', (_event, args: { bg: string; appearance: 'dark' | 'light' }) => {
    try {
      nativeTheme.themeSource = args.appearance
      if (mainWindow && !mainWindow.isDestroyed()) mainWindow.setBackgroundColor(args.bg)
    } catch {
      /* non-fatal */
    }
  })

  ipcMain.handle('app:info', () => ({
    version: app.getVersion(),
    electron: process.versions.electron,
    chrome: process.versions.chrome,
    node: process.versions.node,
    platform: process.platform,
    dataDir: dataDir(),
    packaged: app.isPackaged
  }))
}

app.whenReady().then(() => {
  ensureDataDir()
  registerIpc()
  buildMenu(sendCommand)
  createWindow()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow()
  })
})

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit()
})
