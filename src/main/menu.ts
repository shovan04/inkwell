import { app, Menu, shell, type MenuItemConstructorOptions } from 'electron'

type Send = (commandId: string) => void

/**
 * Native application menu. Every custom item forwards a command id to the renderer,
 * which owns the command registry, so the menu, keyboard shortcuts and the command
 * palette can never drift apart.
 *
 * `registerAccelerator: false` means the shortcut is only *displayed* here — the
 * renderer's keybinding layer handles the actual key press with full context
 * awareness (e.g. Cmd+Backspace must not trash a note while typing in the editor).
 */
function item(label: string, commandId: string, accelerator: string | undefined, send: Send): MenuItemConstructorOptions {
  return {
    label,
    accelerator,
    registerAccelerator: false,
    click: () => send(commandId)
  }
}

export function buildMenu(send: Send): void {
  const isMac = process.platform === 'darwin'
  const sep: MenuItemConstructorOptions = { type: 'separator' }

  const appMenu: MenuItemConstructorOptions = {
    label: app.name,
    submenu: [
      { role: 'about' },
      sep,
      item('Preferences…', 'prefs:open', 'Command+,', send),
      sep,
      { role: 'services' },
      sep,
      { role: 'hide' },
      { role: 'hideOthers' },
      { role: 'unhide' },
      sep,
      { role: 'quit' }
    ]
  }

  const fileMenu: MenuItemConstructorOptions = {
    label: 'File',
    submenu: isMac
      ? [
          item('New Note', 'note:new', 'CmdOrCtrl+N', send),
          item('New Notebook', 'app:new-notebook', 'CmdOrCtrl+Shift+N', send),
          sep,
          item('Export Backup…', 'app:backup-export', undefined, send),
          item('Import Backup…', 'app:backup-import', undefined, send),
          item('Import Markdown Files…', 'app:import-markdown', undefined, send),
          sep,
          { role: 'close' }
        ]
      : [
          item('New Note', 'note:new', 'CmdOrCtrl+N', send),
          item('New Notebook', 'app:new-notebook', 'CmdOrCtrl+Shift+N', send),
          sep,
          item('Settings…', 'prefs:open', 'CmdOrCtrl+,', send),
          sep,
          item('Export Backup…', 'app:backup-export', undefined, send),
          item('Import Backup…', 'app:backup-import', undefined, send),
          item('Import Markdown Files…', 'app:import-markdown', undefined, send),
          sep,
          { role: 'quit' }
        ]
  }

  const noteMenu: MenuItemConstructorOptions = {
    label: 'Note',
    submenu: [
      item('New Note', 'note:new', 'CmdOrCtrl+N', send),
      item('New Notebook', 'app:new-notebook', 'CmdOrCtrl+Shift+N', send),
      sep,
      item('Pin / Unpin Note', 'note:pin', 'CmdOrCtrl+Shift+P', send),
      item('Duplicate Note', 'note:duplicate', 'CmdOrCtrl+D', send),
      item('Move Note to Notebook…', 'note:move', undefined, send),
      sep,
      item('Use Template…', 'note:template-picker', 'CmdOrCtrl+T', send),
      sep,
      item('Copy Note Link', 'note:copy-link', 'CmdOrCtrl+Alt+L', send),
      item('Copy Note as Markdown', 'note:copy-markdown', undefined, send),
      sep,
      item('Export Note as Markdown…', 'note:export-md', undefined, send),
      item('Export Note as HTML…', 'note:export-html', undefined, send),
      sep,
      item('Move Note to Trash', 'note:trash', 'CmdOrCtrl+Backspace', send)
    ]
  }

  const editMenu: MenuItemConstructorOptions = {
    label: 'Edit',
    submenu: [
      { role: 'undo' },
      { role: 'redo' },
      sep,
      { role: 'cut' },
      { role: 'copy' },
      { role: 'paste' },
      { role: 'pasteAndMatchStyle' },
      { role: 'delete' },
      { role: 'selectAll' },
      sep,
      item('Find Notes…', 'search:focus', 'CmdOrCtrl+Shift+F', send),
      item('Search All Notes', 'search:global', 'CmdOrCtrl+Alt+Shift+F', send)
    ]
  }

  const viewMenu: MenuItemConstructorOptions = {
    label: 'View',
    submenu: [
      item('Edit Mode', 'view:mode-edit', undefined, send),
      item('Toggle Editor / Preview', 'view:toggle-preview', 'CmdOrCtrl+E', send),
      item('Toggle Side-by-Side Preview', 'view:split', 'CmdOrCtrl+P', send),
      item('Preview Mode', 'view:mode-preview', undefined, send),
      sep,
      item('Toggle Sidebar', 'nav:toggle-sidebar', 'CmdOrCtrl+/', send),
      item('Distraction Free Mode', 'nav:distraction-free', 'CmdOrCtrl+Shift+D', send),
      sep,
      item('Toggle Light / Dark Theme', 'view:toggle-appearance', 'CmdOrCtrl+Alt+T', send),
      sep,
      { role: 'togglefullscreen' },
      sep,
      { role: 'toggleDevTools' }
    ]
  }

  const navigateMenu: MenuItemConstructorOptions = {
    label: 'Navigate',
    submenu: [
      item('Toggle Telescope', 'nav:palette', 'CmdOrCtrl+K', send),
      item('Run Command…', 'nav:run-command', undefined, send),
      item('Go to Notebook or Workspace…', 'nav:go-notebook', undefined, send),
      item('Search Tags…', 'nav:search-tags', undefined, send),
      item('Go to Heading…', 'nav:toc', undefined, send),
      item('Switch Theme…', 'nav:themes', undefined, send),
      sep,
      item('Back', 'nav:back', isMac ? 'Command+Left' : 'Alt+Left', send),
      item('Forward', 'nav:forward', isMac ? 'Command+Right' : 'Alt+Right', send),
      sep,
      item('All Notes', 'nav:all-notes', 'CmdOrCtrl+1', send),
      item('Templates', 'nav:templates', 'CmdOrCtrl+2', send),
      item('Trash', 'nav:trash', 'CmdOrCtrl+3', send)
    ]
  }

  const formatMenu: MenuItemConstructorOptions = {
    label: 'Format',
    submenu: [
      item('Bold', 'editor:bold', 'CmdOrCtrl+B', send),
      item('Italic', 'editor:italic', 'CmdOrCtrl+I', send),
      item('Strikethrough', 'editor:strike', 'CmdOrCtrl+Shift+X', send),
      item('Inline Code', 'editor:code', 'CmdOrCtrl+Shift+C', send),
      item('Code Block', 'editor:codeblock', 'CmdOrCtrl+Alt+C', send),
      item('Link', 'editor:link', 'CmdOrCtrl+Shift+K', send),
      sep,
      item('Heading 1', 'editor:h1', 'CmdOrCtrl+Alt+1', send),
      item('Heading 2', 'editor:h2', 'CmdOrCtrl+Alt+2', send),
      item('Heading 3', 'editor:h3', 'CmdOrCtrl+Alt+3', send),
      item('Heading 4', 'editor:h4', 'CmdOrCtrl+Alt+4', send),
      sep,
      item('Bullet List', 'editor:ul', 'CmdOrCtrl+Shift+8', send),
      item('Numbered List', 'editor:ol', 'CmdOrCtrl+Shift+7', send),
      item('Task List', 'editor:task', 'CmdOrCtrl+Shift+9', send),
      item('Blockquote', 'editor:quote', 'CmdOrCtrl+Shift+.', send),
      item('Horizontal Rule', 'editor:hr', undefined, send)
    ]
  }

  const windowMenu: MenuItemConstructorOptions = {
    label: 'Window',
    submenu: [{ role: 'minimize' }, { role: 'zoom' }, sep, { role: 'front' }]
  }

  const helpMenu: MenuItemConstructorOptions = {
    role: 'help',
    submenu: [
      {
        label: 'Inkdrop Docs (the app this UI follows)',
        click: () => shell.openExternal('https://docs.inkdrop.app/reference/main-user-interface')
      },
      item('About Inkwell', 'app:settings-about', undefined, send)
    ]
  }

  const template: MenuItemConstructorOptions[] = [
    ...(isMac ? [appMenu] : []),
    fileMenu,
    noteMenu,
    editMenu,
    viewMenu,
    navigateMenu,
    formatMenu,
    windowMenu,
    helpMenu
  ]

  Menu.setApplicationMenu(Menu.buildFromTemplate(template))
}
