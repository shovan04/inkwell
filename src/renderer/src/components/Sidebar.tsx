import { useMemo, type ReactNode } from 'react'
import {
  AlertTriangle,
  BookOpen,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Command,
  FolderPlus,
  Layers,
  LoaderCircle,
  PanelLeftClose,
  Pencil,
  Plus,
  Search,
  Settings,
  SquarePen,
  Trash2,
  X
} from 'lucide-react'
import { useStore } from '../store/useStore'
import { childNotebooks, countNotesInTree, notebookTreeIds } from '../lib/notebooks'
import { STATUS_LABELS, STATUS_ORDER, TAG_COLORS } from '../data/themes'
import { saveNow } from '../lib/persistence'
import { shortcutLabel } from '../lib/shortcuts'
import { formatClock } from '../lib/time'
import { NotebookIcon, cx } from './ui'
import type { MenuItemDef, Notebook, NoteStatus, Tag, View } from '../types'

function SidebarRow({
  icon,
  label,
  count,
  active,
  onClick,
  onContextMenu,
  title
}: {
  icon?: ReactNode
  label: string
  count?: number
  active?: boolean
  onClick: () => void
  onContextMenu?: (e: React.MouseEvent) => void
  title?: string
}): ReactNode {
  return (
    <button
      type="button"
      className={cx('side-row', active && 'is-active')}
      onClick={onClick}
      onContextMenu={onContextMenu}
      title={title}
    >
      {icon && <span className="side-row-icon">{icon}</span>}
      <span className="side-row-label">{label}</span>
      {typeof count === 'number' && <span className="side-row-count">{count}</span>}
    </button>
  )
}

function NotebookRow({ nb, depth }: { nb: Notebook; depth: number }): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const notes = useStore((s) => s.notes)
  const view = useStore((s) => s.view)
  const workspaceId = useStore((s) => s.workspaceId)
  const collapsed = useStore((s) => s.settings.collapsedBooks)

  const children = childNotebooks(notebooks, nb.id)
  const hasChildren = children.length > 0
  const isCollapsed = Boolean(collapsed[nb.id])
  const active = view.type === 'notebook' && view.id === nb.id
  const isWorkspaceRoot = workspaceId === nb.id
  const count = countNotesInTree(notes, notebooks, nb.id)

  const handleContext = (e: React.MouseEvent): void => {
    e.preventDefault()
    e.stopPropagation()
    const s = useStore.getState()
    const items: MenuItemDef[] = [
      { label: 'Open Notebook', icon: BookOpen, onClick: () => s.setView({ type: 'notebook', id: nb.id }) },
      isWorkspaceRoot
        ? { label: 'Exit Workspace', icon: X, onClick: () => s.exitWorkspace() }
        : { label: 'Open as Workspace', icon: Layers, onClick: () => s.openWorkspace(nb.id) },
      { separator: true },
      { label: 'New Note in Notebook', icon: SquarePen, onClick: () => s.createNote({ bookId: nb.id, asTemplate: false }) },
      { label: 'New Sub-notebook…', icon: FolderPlus, onClick: () => s.openDialog({ kind: 'new-notebook', parentId: nb.id }) },
      { label: 'Rename…', icon: Pencil, onClick: () => s.openDialog({ kind: 'rename-notebook', id: nb.id }) },
      { separator: true },
      {
        label: 'Delete Notebook…',
        icon: Trash2,
        danger: true,
        disabled: notebooks.length <= 1,
        onClick: () => s.openDialog({ kind: 'delete-notebook', id: nb.id })
      }
    ]
    s.openMenu({ x: e.clientX, y: e.clientY, items })
  }

  return (
    <>
      <div
        className={cx('side-row book-row', active && 'is-active', isWorkspaceRoot && 'is-workspace')}
        style={{ paddingLeft: 6 + depth * 14 }}
        onClick={() => useStore.getState().setView({ type: 'notebook', id: nb.id })}
        onDoubleClick={() => useStore.getState().openWorkspace(nb.id)}
        onContextMenu={handleContext}
        role="button"
        tabIndex={-1}
        title={active ? nb.name : `${nb.name} — double-click to open as workspace`}
      >
        {hasChildren ? (
          <button
            type="button"
            className="book-chevron"
            aria-label={isCollapsed ? 'Expand notebook' : 'Collapse notebook'}
            onClick={(e) => {
              e.stopPropagation()
              useStore.getState().toggleBookCollapsed(nb.id)
            }}
          >
            {isCollapsed ? <ChevronRight size={13} /> : <ChevronDown size={13} />}
          </button>
        ) : (
          <span className="book-chevron-spacer" />
        )}
        <NotebookIcon name={nb.icon} size={15} className="side-row-icon" />
        <span className="side-row-label">{nb.name}</span>
        {isWorkspaceRoot && <Layers size={12} className="ws-mark" />}
        <span className="side-row-count">{count}</span>
      </div>
      {hasChildren && !isCollapsed && <NotebookTree parentId={nb.id} depth={depth + 1} />}
    </>
  )
}

function NotebookTree({ parentId, depth }: { parentId: string | null; depth: number }): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const children = childNotebooks(notebooks, parentId)
  return (
    <>
      {children.map((nb) => (
        <NotebookRow key={nb.id} nb={nb} depth={depth} />
      ))}
    </>
  )
}

function tagContextMenu(e: React.MouseEvent, tag: Tag): void {
  e.preventDefault()
  e.stopPropagation()
  const s = useStore.getState()
  const items: MenuItemDef[] = [
    { label: `Show notes tagged #${tag.name}`, icon: Search, onClick: () => s.setView({ type: 'tag', id: tag.id }) },
    { label: 'Rename…', icon: Pencil, onClick: () => s.openDialog({ kind: 'rename-tag', id: tag.id }) },
    {
      swatches: TAG_COLORS.map((c) => c.value),
      swatchActive: tag.color,
      onSwatch: (color) => s.setTagColor(tag.id, color)
    },
    { separator: true },
    { label: 'Delete Tag…', icon: Trash2, danger: true, onClick: () => s.openDialog({ kind: 'delete-tag', id: tag.id }) }
  ]
  s.openMenu({ x: e.clientX, y: e.clientY, items })
}

export function Sidebar(): ReactNode {
  const notebooks = useStore((s) => s.notebooks)
  const notes = useStore((s) => s.notes)
  const tags = useStore((s) => s.tags)
  const view = useStore((s) => s.view)
  const workspaceId = useStore((s) => s.workspaceId)
  const saveState = useStore((s) => s.saveState)
  const lastSavedAt = useStore((s) => s.lastSavedAt)

  const wsIds = useMemo(() => (workspaceId ? notebookTreeIds(notebooks, workspaceId) : null), [notebooks, workspaceId])
  const wsName = workspaceId ? notebooks.find((b) => b.id === workspaceId)?.name : null

  const stats = useMemo(() => {
    const inScope = (bookId: string): boolean => !wsIds || wsIds.has(bookId)
    let live = 0
    let pinned = 0
    let trashed = 0
    let templates = 0
    const byStatus: Record<string, number> = {}
    const byTag: Record<string, number> = {}
    for (const n of notes) {
      if (n.isTemplate) {
        if (!n.deletedAt) templates++
        continue
      }
      if (n.deletedAt) {
        trashed++
        continue
      }
      if (!inScope(n.bookId)) continue
      live++
      if (n.pinned) pinned++
      byStatus[n.status] = (byStatus[n.status] ?? 0) + 1
      for (const t of n.tags) byTag[t] = (byTag[t] ?? 0) + 1
    }
    return { live, pinned, trashed, templates, byStatus, byTag }
  }, [notes, wsIds])

  const go = (v: View): void => {
    useStore.getState().setView(v)
  }

  const addNotebook = (): void => {
    const s = useStore.getState()
    const parentId = s.view.type === 'notebook' ? s.view.id : null
    s.openDialog({ kind: 'new-notebook', parentId })
  }

  const saveLabel =
    saveState === 'saving'
      ? 'Saving…'
      : saveState === 'error'
        ? 'Save failed — click to retry'
        : saveState === 'saved' && lastSavedAt
          ? `Saved · ${formatClock(lastSavedAt)}`
          : 'Autosave on'

  return (
    <aside className="sidebar">
      <div className="sidebar-drag drag-region" />
      <nav className="sidebar-scroll" aria-label="Workspace navigation">
        <div className="side-group">
          <SidebarRow
            icon={<BookOpen size={15} strokeWidth={1.8} />}
            label="All Notes"
            count={stats.live}
            active={view.type === 'all'}
            onClick={() => go({ type: 'all' })}
          />
          <SidebarRow
            icon={<Star size={15} strokeWidth={1.8} />}
            label="Pinned"
            count={stats.pinned}
            active={view.type === 'pinned'}
            onClick={() => go({ type: 'pinned' })}
          />
          <SidebarRow
            icon={<LayoutTemplateIcon />}
            label="Templates"
            count={stats.templates}
            active={view.type === 'templates'}
            onClick={() => go({ type: 'templates' })}
          />
        </div>

        <div className="side-heading">
          <span>Notebooks</span>
          <span className="side-heading-actions">
            <button
              type="button"
              className="side-mini-btn"
              title="Go to notebook (Telescope)"
              onClick={() => useStore.getState().openPalette({ prefix: 'b' })}
            >
              <Search size={13} />
            </button>
            <button type="button" className="side-mini-btn" title="New notebook" onClick={addNotebook}>
              <Plus size={15} />
            </button>
          </span>
        </div>

        {workspaceId && wsName && (
          <div className="ws-banner">
            <Layers size={13} />
            <span className="ws-banner-label">
              Workspace · <strong>{wsName}</strong>
            </span>
            <button type="button" title="Exit workspace" onClick={() => useStore.getState().exitWorkspace()}>
              <X size={13} />
            </button>
          </div>
        )}

        <div className="side-tree">
          <NotebookTree parentId={null} depth={0} />
        </div>

        <div className="side-heading">
          <span>Status</span>
        </div>
        <div className="side-group">
          {STATUS_ORDER.map((status: NoteStatus) => (
            <SidebarRow
              key={status}
              icon={<span className="status-dot" style={{ background: `var(--status-${status})` }} />}
              label={STATUS_LABELS[status]}
              count={stats.byStatus[status] ?? 0}
              active={view.type === 'status' && view.status === status}
              onClick={() => go({ type: 'status', status })}
            />
          ))}
        </div>

        <div className="side-heading">
          <span>Tags</span>
          <span className="side-heading-actions">
            <button
              type="button"
              className="side-mini-btn"
              title="Search tags (Telescope)"
              onClick={() => useStore.getState().openPalette({ prefix: 't' })}
            >
              <Search size={13} />
            </button>
            <button
              type="button"
              className="side-mini-btn"
              title="New tag"
              onClick={() => useStore.getState().openDialog({ kind: 'new-tag' })}
            >
              <Plus size={15} />
            </button>
          </span>
        </div>
        <div className="side-group tags-group">
          {tags.length === 0 && <div className="side-empty">No tags yet — add one from any note.</div>}
          {tags.map((tag) => (
            <button
              key={tag.id}
              type="button"
              className={cx('side-row tag-row', view.type === 'tag' && view.id === tag.id && 'is-active')}
              onClick={() => go({ type: 'tag', id: tag.id })}
              onContextMenu={(e) => tagContextMenu(e, tag)}
              title={`#${tag.name}`}
            >
              <span className="side-row-icon">
                <span className="tag-dot" style={{ background: tag.color }} />
              </span>
              <span className="side-row-label">{tag.name}</span>
              <span className="side-row-count">{stats.byTag[tag.id] ?? 0}</span>
            </button>
          ))}
        </div>
      </nav>

      <footer className="sidebar-footer">
        <button
          type="button"
          className={cx('save-status', `is-${saveState}`)}
          title="Inkwell saves automatically to data.json on this computer. Click to save now."
          onClick={() => {
            void saveNow().then(() => {
              const s = useStore.getState()
              if (s.saveState === 'saved') s.pushToast('Workspace saved', { kind: 'success', duration: 1600 })
              else if (s.saveState === 'error') s.pushToast('Could not save workspace', { kind: 'error' })
            })
          }}
        >
          {saveState === 'saving' ? (
            <LoaderCircle size={13} className="spin" />
          ) : saveState === 'error' ? (
            <AlertTriangle size={13} />
          ) : (
            <CheckCircle2 size={13} />
          )}
          <span>{saveLabel}</span>
        </button>
        <div className="sidebar-footer-row">
          <button
            type="button"
            className="footer-cmd"
            title="Open Telescope"
            onClick={() => useStore.getState().openPalette()}
          >
            <Command size={12} />
            <span>{shortcutLabel('nav:palette')?.replace('⌘', '') ?? 'K'}</span>
            <span className="footer-cmd-label">Commands</span>
          </button>
          <span className="flex-spacer" />
          <button
            type="button"
            className="icon-btn sm"
            title="Preferences"
            onClick={() => useStore.getState().openSettings()}
          >
            <Settings size={15} />
          </button>
          <button
            type="button"
            className="icon-btn sm"
            title="Hide sidebar"
            onClick={() => useStore.getState().toggleSidebar()}
          >
            <PanelLeftClose size={15} />
          </button>
        </div>
      </footer>
    </aside>
  )
}

function LayoutTemplateIcon(): ReactNode {
  return (
    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <rect x="3" y="4" width="18" height="16" rx="2.5" />
      <path d="M3 9.5h18" />
      <path d="M9.5 9.5V20" />
    </svg>
  )
}

function Star(props: { size?: number; strokeWidth?: number }): ReactNode {
  return (
    <svg width={props.size ?? 15} height={props.size ?? 15} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={props.strokeWidth ?? 1.8} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M12 3.2l2.7 5.5 6 .9-4.35 4.24 1.03 6-5.38-2.83-5.38 2.83 1.03-6L3.3 9.6l6-.9L12 3.2z" />
    </svg>
  )
}
