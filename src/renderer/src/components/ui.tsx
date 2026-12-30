import type { CSSProperties, ReactNode } from 'react'
import {
  Archive,
  Book,
  BookOpen,
  Bookmark,
  Briefcase,
  Bug,
  Calendar,
  Camera,
  CheckSquare,
  Code,
  Coffee,
  Compass,
  DollarSign,
  Dumbbell,
  Feather,
  FileInput,
  FileText,
  Flag,
  FlaskConical,
  Folder,
  FolderKanban,
  FolderOpen,
  Gift,
  Globe,
  GraduationCap,
  Heart,
  Home,
  Inbox,
  Key,
  Layers,
  Leaf,
  Lightbulb,
  Map,
  MessageSquare,
  Music,
  Notebook,
  NotebookPen,
  Package,
  Palette,
  Paperclip,
  PencilRuler,
  PenTool,
  Phone,
  Plane,
  Puzzle,
  Rocket,
  Scissors,
  ShoppingCart,
  Smile,
  Sparkles,
  Sprout,
  Star,
  Tag,
  Terminal,
  Trophy,
  Truck,
  Umbrella,
  Users,
  Wallet,
  Watch,
  Wrench,
  Zap,
  type LucideIcon
} from 'lucide-react'
import type { Theme } from '../data/themes'

export function cx(...parts: Array<string | false | null | undefined>): string {
  return parts.filter(Boolean).join(' ')
}

export const NOTEBOOK_ICONS: Record<string, LucideIcon> = {
  inbox: Inbox,
  rocket: Rocket,
  sparkles: Sparkles,
  'file-text': FileText,
  'file-input': FileInput,
  'folder-kanban': FolderKanban,
  'pen-tool': PenTool,
  'notebook-pen': NotebookPen,
  notebook: Notebook,
  folder: Folder,
  'folder-open': FolderOpen,
  'book-open': BookOpen,
  book: Book,
  star: Star,
  briefcase: Briefcase,
  lightbulb: Lightbulb,
  code: Code,
  heart: Heart,
  home: Home,
  'graduation-cap': GraduationCap,
  plane: Plane,
  coffee: Coffee,
  music: Music,
  camera: Camera,
  wrench: Wrench,
  'flask-conical': FlaskConical,
  globe: Globe,
  tag: Tag,
  archive: Archive,
  bookmark: Bookmark,
  calendar: Calendar,
  'check-square': CheckSquare,
  'dollar-sign': DollarSign,
  dumbbell: Dumbbell,
  flag: Flag,
  gift: Gift,
  leaf: Leaf,
  map: Map,
  'message-square': MessageSquare,
  palette: Palette,
  phone: Phone,
  'shopping-cart': ShoppingCart,
  terminal: Terminal,
  trophy: Trophy,
  umbrella: Umbrella,
  zap: Zap,
  bug: Bug,
  layers: Layers,
  feather: Feather,
  compass: Compass,
  'pencil-ruler': PencilRuler,
  users: Users,
  wallet: Wallet,
  watch: Watch,
  smile: Smile,
  sprout: Sprout,
  puzzle: Puzzle,
  key: Key,
  package: Package,
  paperclip: Paperclip,
  scissors: Scissors,
  truck: Truck
}

export function notebookIcon(name: string | undefined): LucideIcon {
  return NOTEBOOK_ICONS[name ?? ''] ?? Notebook
}

export function NotebookIcon({ name, size = 15, className }: { name?: string; size?: number; className?: string }): ReactNode {
  const Icon = notebookIcon(name)
  return <Icon size={size} className={className} strokeWidth={1.8} />
}

/** Renders text with fuzzy-matched character indices highlighted. */
export function HighlightMatches({ text, indices }: { text: string; indices?: number[] }): ReactNode {
  if (!indices || indices.length === 0) return <>{text}</>
  const set = new Set(indices)
  const out: ReactNode[] = []
  let buf = ''
  let bufHit = false
  const flush = (key: number): void => {
    if (!buf) return
    if (bufHit) out.push(<mark key={key} className="fuzzy-hit">{buf}</mark>)
    else out.push(<span key={key}>{buf}</span>)
    buf = ''
  }
  for (let i = 0; i < text.length; i++) {
    const hit = set.has(i)
    if (hit !== bufHit) {
      flush(i)
      bufHit = hit
    }
    buf += text[i]
  }
  flush(text.length)
  return <>{out}</>
}

/** Renders text with search-term highlights (case-insensitive substrings). */
export function HighlightTermsText({ text, terms }: { text: string; terms: string[] }): ReactNode {
  if (terms.length === 0 || !text) return <>{text}</>
  const lower = text.toLowerCase()
  const lowerTerms = terms.map((t) => t.toLowerCase()).filter(Boolean)
  if (lowerTerms.length === 0) return <>{text}</>
  const out: ReactNode[] = []
  let i = 0
  let key = 0
  while (i < text.length) {
    let matched: string | null = null
    for (const t of lowerTerms) {
      if (lower.startsWith(t, i)) {
        if (!matched || t.length > matched.length) matched = t
      }
    }
    if (matched) {
      out.push(<mark key={key++} className="search-hit">{text.slice(i, i + matched.length)}</mark>)
      i += matched.length
    } else {
      let next = i + 1
      while (next < text.length) {
        if (lowerTerms.some((t) => lower.startsWith(t, next))) break
        next++
      }
      out.push(<span key={key++}>{text.slice(i, next)}</span>)
      i = next
    }
  }
  return <>{out}</>
}

/** Small color swatch that hints at a theme's palette (sidebar / list / editor / accent). */
export function ThemeSwatch({ theme, className, style }: { theme: Theme; className?: string; style?: CSSProperties }): ReactNode {
  return (
    <span
      className={cx('theme-swatch', className)}
      style={{
        background: `linear-gradient(90deg, ${theme.sidebar} 0 24%, ${theme.list} 24% 48%, ${theme.editor} 48% 100%)`,
        ...style
      }}
      aria-hidden="true"
    >
      <span className="theme-swatch-accent" style={{ background: theme.accent }} />
      <span className="theme-swatch-line" style={{ background: theme.text }} />
      <span className="theme-swatch-line short" style={{ background: theme.textMuted }} />
    </span>
  )
}

export function Toggle({
  checked,
  onChange,
  label,
  hint,
  disabled
}: {
  checked: boolean
  onChange: (next: boolean) => void
  label: string
  hint?: string
  disabled?: boolean
}): ReactNode {
  return (
    <label className={cx('toggle-row', disabled && 'is-disabled')}>
      <span className="toggle-text">
        <span className="toggle-label">{label}</span>
        {hint && <span className="toggle-hint">{hint}</span>}
      </span>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        aria-label={label}
        disabled={disabled}
        className={cx('switch', checked && 'is-on')}
        onClick={() => onChange(!checked)}
      >
        <span className="switch-thumb" />
      </button>
    </label>
  )
}

export function Kbd({ children }: { children: ReactNode }): ReactNode {
  return <kbd className="kbd">{children}</kbd>
}
