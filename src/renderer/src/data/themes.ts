import type { NoteStatus, Settings, ThemeAppearance } from '../types'

export interface ThemeSyntax {
  keyword: string
  string: string
  number: string
  comment: string
  function: string
  variable: string
  type: string
  tag: string
  attr: string
  operator: string
  punctuation: string
  heading: string
  link: string
  url: string
  meta: string
  property: string
  literal: string
  inserted: string
  deleted: string
  invalid: string
}

export interface Theme {
  id: string
  name: string
  appearance: ThemeAppearance
  sidebar: string
  list: string
  editor: string
  elevated: string
  input: string
  code: string
  codeHeader: string
  border: string
  borderSubtle: string
  text: string
  textSecondary: string
  textMuted: string
  accent: string
  accentContrast: string
  danger: string
  success: string
  warning: string
  selection: string
  editorCaret: string
  editorLine: string
  editorGutter: string
  editorSelection: string
  syntax: ThemeSyntax
  status: Record<Exclude<NoteStatus, 'none'>, string>
  preview: { heading: string; link: string; quoteBar: string; hr: string }
}

export const THEMES: Theme[] = [
  {
    id: 'midnight',
    name: 'Midnight Ink',
    appearance: 'dark',
    sidebar: '#14151b',
    list: '#191b22',
    editor: '#1e2029',
    elevated: '#262935',
    input: '#22242e',
    code: '#16181f',
    codeHeader: '#1f222c',
    border: 'rgba(255,255,255,0.08)',
    borderSubtle: 'rgba(255,255,255,0.05)',
    text: '#e6e8ef',
    textSecondary: '#a6acbd',
    textMuted: '#70768a',
    accent: '#5d7bf5',
    accentContrast: '#ffffff',
    danger: '#f0616d',
    success: '#3fbf8f',
    warning: '#e5a54b',
    selection: 'rgba(93,123,245,0.30)',
    editorCaret: '#8ea6ff',
    editorLine: 'rgba(255,255,255,0.032)',
    editorGutter: '#565c70',
    editorSelection: 'rgba(93,123,245,0.34)',
    syntax: {
      keyword: '#bb9af7',
      string: '#9ece6a',
      number: '#ff9e64',
      comment: '#5c6378',
      function: '#7aa2f7',
      variable: '#c0caf5',
      type: '#2ac3de',
      tag: '#f7768e',
      attr: '#e0af68',
      operator: '#89ddff',
      punctuation: '#8b93a7',
      heading: '#82aaff',
      link: '#7dcfff',
      url: '#7dcfff',
      meta: '#e0af68',
      property: '#73daca',
      literal: '#ff9e64',
      inserted: '#9ece6a',
      deleted: '#f7768e',
      invalid: '#ff5370'
    },
    status: { active: '#5d8bf4', onHold: '#e0af68', completed: '#4db88a', dropped: '#e06c75' },
    preview: { heading: '#e6e8ef', link: '#7aa2f7', quoteBar: '#5d7bf5', hr: 'rgba(255,255,255,0.12)' }
  },
  {
    id: 'graphite',
    name: 'Graphite',
    appearance: 'dark',
    sidebar: '#161616',
    list: '#1c1c1c',
    editor: '#222222',
    elevated: '#2b2b2b',
    input: '#272727',
    code: '#1a1a1a',
    codeHeader: '#252525',
    border: 'rgba(255,255,255,0.085)',
    borderSubtle: 'rgba(255,255,255,0.05)',
    text: '#ececec',
    textSecondary: '#b4b4b4',
    textMuted: '#7c7c7c',
    accent: '#e2a03f',
    accentContrast: '#1c1408',
    danger: '#ef6b6b',
    success: '#58b98a',
    warning: '#e2a03f',
    selection: 'rgba(226,160,63,0.28)',
    editorCaret: '#e2a03f',
    editorLine: 'rgba(255,255,255,0.032)',
    editorGutter: '#5f5f5f',
    editorSelection: 'rgba(226,160,63,0.3)',
    syntax: {
      keyword: '#e58e7a',
      string: '#a6c98a',
      number: '#e2a03f',
      comment: '#6f6f6f',
      function: '#e6c07b',
      variable: '#e8e8e8',
      type: '#7fbbb3',
      tag: '#e58e7a',
      attr: '#e2a03f',
      operator: '#a0a0a0',
      punctuation: '#9a9a9a',
      heading: '#f0c987',
      link: '#e6c07b',
      url: '#e6c07b',
      meta: '#c9a26b',
      property: '#a6c98a',
      literal: '#e2a03f',
      inserted: '#58b98a',
      deleted: '#ef6b6b',
      invalid: '#ef6b6b'
    },
    status: { active: '#6aa5e0', onHold: '#e2a03f', completed: '#58b98a', dropped: '#ef6b6b' },
    preview: { heading: '#f0f0f0', link: '#e6c07b', quoteBar: '#e2a03f', hr: 'rgba(255,255,255,0.13)' }
  },
  {
    id: 'nord',
    name: 'Nord',
    appearance: 'dark',
    sidebar: '#242933',
    list: '#2a303c',
    editor: '#2e3440',
    elevated: '#3b4252',
    input: '#343b49',
    code: '#272c36',
    codeHeader: '#333a48',
    border: 'rgba(216,222,233,0.10)',
    borderSubtle: 'rgba(216,222,233,0.06)',
    text: '#eceff4',
    textSecondary: '#c0c8d6',
    textMuted: '#8792a6',
    accent: '#88c0d0',
    accentContrast: '#1c222c',
    danger: '#bf616a',
    success: '#a3be8c',
    warning: '#ebcb8b',
    selection: 'rgba(136,192,208,0.28)',
    editorCaret: '#88c0d0',
    editorLine: 'rgba(255,255,255,0.03)',
    editorGutter: '#616e88',
    editorSelection: 'rgba(136,192,208,0.3)',
    syntax: {
      keyword: '#81a1c1',
      string: '#a3be8c',
      number: '#b48ead',
      comment: '#616e88',
      function: '#88c0d0',
      variable: '#d8dee9',
      type: '#8fbcbb',
      tag: '#81a1c1',
      attr: '#8fbcbb',
      operator: '#81a1c1',
      punctuation: '#aeb8c9',
      heading: '#88c0d0',
      link: '#88c0d0',
      url: '#88c0d0',
      meta: '#ebcb8b',
      property: '#d8dee9',
      literal: '#81a1c1',
      inserted: '#a3be8c',
      deleted: '#bf616a',
      invalid: '#bf616a'
    },
    status: { active: '#81a1c1', onHold: '#ebcb8b', completed: '#a3be8c', dropped: '#bf616a' },
    preview: { heading: '#eceff4', link: '#88c0d0', quoteBar: '#88c0d0', hr: 'rgba(216,222,233,0.15)' }
  },
  {
    id: 'everforest',
    name: 'Everforest',
    appearance: 'dark',
    sidebar: '#232a2e',
    list: '#293136',
    editor: '#2d353b',
    elevated: '#343f44',
    input: '#333d42',
    code: '#272e33',
    codeHeader: '#313a3f',
    border: 'rgba(211,198,170,0.10)',
    borderSubtle: 'rgba(211,198,170,0.06)',
    text: '#d3c6aa',
    textSecondary: '#b8bcae',
    textMuted: '#859289',
    accent: '#a7c080',
    accentContrast: '#1c241d',
    danger: '#e67e80',
    success: '#a7c080',
    warning: '#dbbc7f',
    selection: 'rgba(167,192,128,0.26)',
    editorCaret: '#a7c080',
    editorLine: 'rgba(255,255,255,0.035)',
    editorGutter: '#5c6a64',
    editorSelection: 'rgba(167,192,128,0.28)',
    syntax: {
      keyword: '#e67e80',
      string: '#a7c080',
      number: '#d699b6',
      comment: '#76817a',
      function: '#7fbbb3',
      variable: '#d3c6aa',
      type: '#dbbc7f',
      tag: '#e69875',
      attr: '#a7c080',
      operator: '#e69875',
      punctuation: '#9da9a0',
      heading: '#a7c080',
      link: '#7fbbb3',
      url: '#7fbbb3',
      meta: '#d699b6',
      property: '#83c092',
      literal: '#d699b6',
      inserted: '#a7c080',
      deleted: '#e67e80',
      invalid: '#e67e80'
    },
    status: { active: '#7fbbb3', onHold: '#dbbc7f', completed: '#a7c080', dropped: '#e67e80' },
    preview: { heading: '#d3c6aa', link: '#7fbbb3', quoteBar: '#a7c080', hr: 'rgba(211,198,170,0.15)' }
  },
  {
    id: 'paper',
    name: 'Paper',
    appearance: 'light',
    sidebar: '#f1efe9',
    list: '#f7f5f0',
    editor: '#fffdf8',
    elevated: '#ffffff',
    input: '#ffffff',
    code: '#f4f1ea',
    codeHeader: '#eae6dc',
    border: 'rgba(40,35,25,0.11)',
    borderSubtle: 'rgba(40,35,25,0.065)',
    text: '#2b2a27',
    textSecondary: '#66635c',
    textMuted: '#98948a',
    accent: '#4263eb',
    accentContrast: '#ffffff',
    danger: '#d64545',
    success: '#2f9e6e',
    warning: '#c98a1b',
    selection: 'rgba(66,99,235,0.20)',
    editorCaret: '#2b2a27',
    editorLine: 'rgba(60,50,30,0.035)',
    editorGutter: '#b3aea2',
    editorSelection: 'rgba(66,99,235,0.20)',
    syntax: {
      keyword: '#b5307c',
      string: '#3d8a45',
      number: '#b35c1e',
      comment: '#a39e93',
      function: '#3b6fc4',
      variable: '#2b2a27',
      type: '#0e7c86',
      tag: '#b5307c',
      attr: '#b35c1e',
      operator: '#6b6a66',
      punctuation: '#8a877f',
      heading: '#2b2a27',
      link: '#4263eb',
      url: '#4263eb',
      meta: '#8a6d1f',
      property: '#2f7d5b',
      literal: '#b35c1e',
      inserted: '#2f9e6e',
      deleted: '#d64545',
      invalid: '#d64545'
    },
    status: { active: '#4263eb', onHold: '#c98a1b', completed: '#2f9e6e', dropped: '#d64545' },
    preview: { heading: '#25231f', link: '#4263eb', quoteBar: '#4263eb', hr: 'rgba(40,35,25,0.14)' }
  },
  {
    id: 'solarized-light',
    name: 'Solarized Light',
    appearance: 'light',
    sidebar: '#eee8d5',
    list: '#f6f1e1',
    editor: '#fdf6e3',
    elevated: '#fffbf0',
    input: '#fffdf5',
    code: '#f3edda',
    codeHeader: '#e9e2cd',
    border: 'rgba(7,54,66,0.12)',
    borderSubtle: 'rgba(7,54,66,0.07)',
    text: '#3b5158',
    textSecondary: '#667c82',
    textMuted: '#94a5a7',
    accent: '#268bd2',
    accentContrast: '#ffffff',
    danger: '#dc322f',
    success: '#7a8a00',
    warning: '#b58900',
    selection: 'rgba(38,139,210,0.22)',
    editorCaret: '#268bd2',
    editorLine: 'rgba(7,54,66,0.035)',
    editorGutter: '#a3b0ac',
    editorSelection: 'rgba(38,139,210,0.22)',
    syntax: {
      keyword: '#859900',
      string: '#2aa198',
      number: '#d33682',
      comment: '#93a1a1',
      function: '#268bd2',
      variable: '#3b5158',
      type: '#b58900',
      tag: '#268bd2',
      attr: '#b58900',
      operator: '#859900',
      punctuation: '#7d9196',
      heading: '#268bd2',
      link: '#268bd2',
      url: '#268bd2',
      meta: '#cb4b16',
      property: '#268bd2',
      literal: '#2aa198',
      inserted: '#859900',
      deleted: '#dc322f',
      invalid: '#dc322f'
    },
    status: { active: '#268bd2', onHold: '#b58900', completed: '#7a8a00', dropped: '#dc322f' },
    preview: { heading: '#073642', link: '#268bd2', quoteBar: '#268bd2', hr: 'rgba(7,54,66,0.15)' }
  },
  {
    id: 'sepia',
    name: 'Sepia',
    appearance: 'light',
    sidebar: '#ede4d3',
    list: '#f4ecdc',
    editor: '#fbf5e9',
    elevated: '#fffaf0',
    input: '#fffaf0',
    code: '#f1e8d7',
    codeHeader: '#e7dcc7',
    border: 'rgba(70,50,25,0.13)',
    borderSubtle: 'rgba(70,50,25,0.075)',
    text: '#463a2c',
    textSecondary: '#7a6a56',
    textMuted: '#a5967f',
    accent: '#b25e34',
    accentContrast: '#ffffff',
    danger: '#c0392b',
    success: '#4e8a5a',
    warning: '#c08a2e',
    selection: 'rgba(178,94,52,0.20)',
    editorCaret: '#8a4a2a',
    editorLine: 'rgba(90,60,20,0.04)',
    editorGutter: '#c0b29c',
    editorSelection: 'rgba(178,94,52,0.22)',
    syntax: {
      keyword: '#a03a5e',
      string: '#4f7d55',
      number: '#b5651d',
      comment: '#a3957f',
      function: '#3f6d8e',
      variable: '#463a2c',
      type: '#8a6d1f',
      tag: '#a03a5e',
      attr: '#b5651d',
      operator: '#7a6a56',
      punctuation: '#8f8069',
      heading: '#33291d',
      link: '#a04f28',
      url: '#a04f28',
      meta: '#8a6d1f',
      property: '#4f7d55',
      literal: '#b5651d',
      inserted: '#4e8a5a',
      deleted: '#c0392b',
      invalid: '#c0392b'
    },
    status: { active: '#3f6d8e', onHold: '#c08a2e', completed: '#4e8a5a', dropped: '#c0392b' },
    preview: { heading: '#33291d', link: '#a04f28', quoteBar: '#b25e34', hr: 'rgba(70,50,25,0.16)' }
  },
  {
    id: 'lilac',
    name: 'Lilac',
    appearance: 'light',
    sidebar: '#ecebf5',
    list: '#f3f2fa',
    editor: '#faf9ff',
    elevated: '#ffffff',
    input: '#ffffff',
    code: '#f1f0f8',
    codeHeader: '#e8e6f3',
    border: 'rgba(45,42,62,0.11)',
    borderSubtle: 'rgba(45,42,62,0.065)',
    text: '#2d2a3e',
    textSecondary: '#65617c',
    textMuted: '#9a96b0',
    accent: '#6c56d9',
    accentContrast: '#ffffff',
    danger: '#d1435b',
    success: '#2e9e76',
    warning: '#c2892b',
    selection: 'rgba(108,86,217,0.20)',
    editorCaret: '#6c56d9',
    editorLine: 'rgba(60,40,120,0.035)',
    editorGutter: '#b6b2c9',
    editorSelection: 'rgba(108,86,217,0.22)',
    syntax: {
      keyword: '#8f3fb8',
      string: '#2e8a6a',
      number: '#c4652b',
      comment: '#a09cb5',
      function: '#4a6fd4',
      variable: '#2d2a3e',
      type: '#0f8a9a',
      tag: '#c4457a',
      attr: '#c4652b',
      operator: '#77738e',
      punctuation: '#8f8ba6',
      heading: '#2d2a3e',
      link: '#6c56d9',
      url: '#6c56d9',
      meta: '#8a6d1f',
      property: '#3f7f9e',
      literal: '#c4652b',
      inserted: '#2e9e76',
      deleted: '#d1435b',
      invalid: '#d1435b'
    },
    status: { active: '#6c56d9', onHold: '#c2892b', completed: '#2e9e76', dropped: '#d1435b' },
    preview: { heading: '#26233a', link: '#6c56d9', quoteBar: '#6c56d9', hr: 'rgba(45,42,62,0.14)' }
  }
]

export const DEFAULT_THEME_ID = 'midnight'

export function getTheme(id: string): Theme {
  return THEMES.find((t) => t.id === id) ?? THEMES[0]
}

/** Converts a theme into CSS custom properties applied to <html>. Derived shades use color-mix so each theme stays compact. */
export function themeToCssVars(t: Theme): Record<string, string> {
  const dark = t.appearance === 'dark'
  const s = t.syntax
  return {
    '--bg-sidebar': t.sidebar,
    '--bg-list': t.list,
    '--bg-editor': t.editor,
    '--bg-elevated': t.elevated,
    '--bg-input': t.input,
    '--bg-code': t.code,
    '--bg-code-header': t.codeHeader,
    '--bg-hover': `color-mix(in srgb, ${t.text} 7%, transparent)`,
    '--bg-hover-strong': `color-mix(in srgb, ${t.text} 12%, transparent)`,
    '--bg-active': `color-mix(in srgb, ${t.accent} 17%, transparent)`,
    '--bg-active-neutral': `color-mix(in srgb, ${t.text} 9%, transparent)`,
    '--bg-pressed': `color-mix(in srgb, ${t.text} 14%, transparent)`,
    '--border': t.border,
    '--border-subtle': t.borderSubtle,
    '--border-strong': `color-mix(in srgb, ${t.text} 22%, transparent)`,
    '--text': t.text,
    '--text-2': t.textSecondary,
    '--text-3': t.textMuted,
    '--text-4': `color-mix(in srgb, ${t.textMuted} 62%, transparent)`,
    '--accent': t.accent,
    '--accent-contrast': t.accentContrast,
    '--accent-soft': `color-mix(in srgb, ${t.accent} 16%, transparent)`,
    '--accent-softer': `color-mix(in srgb, ${t.accent} 9%, transparent)`,
    '--accent-text': dark ? `color-mix(in srgb, ${t.accent} 78%, white)` : t.accent,
    '--danger': t.danger,
    '--danger-soft': `color-mix(in srgb, ${t.danger} 14%, transparent)`,
    '--danger-text': dark ? `color-mix(in srgb, ${t.danger} 80%, white)` : t.danger,
    '--success': t.success,
    '--success-soft': `color-mix(in srgb, ${t.success} 14%, transparent)`,
    '--warning': t.warning,
    '--warning-soft': `color-mix(in srgb, ${t.warning} 14%, transparent)`,
    '--selection': t.selection,
    '--editor-bg': t.editor,
    '--editor-text': t.text,
    '--editor-caret': t.editorCaret,
    '--editor-line': t.editorLine,
    '--editor-gutter': t.editorGutter,
    '--editor-selection': t.editorSelection,
    '--syn-keyword': s.keyword,
    '--syn-string': s.string,
    '--syn-number': s.number,
    '--syn-comment': s.comment,
    '--syn-function': s.function,
    '--syn-variable': s.variable,
    '--syn-type': s.type,
    '--syn-tag': s.tag,
    '--syn-attr': s.attr,
    '--syn-operator': s.operator,
    '--syn-punctuation': s.punctuation,
    '--syn-heading': s.heading,
    '--syn-link': s.link,
    '--syn-url': s.url,
    '--syn-meta': s.meta,
    '--syn-property': s.property,
    '--syn-literal': s.literal,
    '--syn-inserted': s.inserted,
    '--syn-deleted': s.deleted,
    '--syn-invalid': s.invalid,
    '--status-active': t.status.active,
    '--status-onHold': t.status.onHold,
    '--status-completed': t.status.completed,
    '--status-dropped': t.status.dropped,
    '--status-none': t.textMuted,
    '--preview-heading': t.preview.heading,
    '--preview-link': t.preview.link,
    '--preview-quote': t.preview.quoteBar,
    '--preview-hr': t.preview.hr,
    '--shadow-sm': dark ? '0 1px 2px rgba(0,0,0,0.35)' : '0 1px 2px rgba(30,25,15,0.08)',
    '--shadow-md': dark ? '0 6px 18px rgba(0,0,0,0.38), 0 1px 2px rgba(0,0,0,0.3)' : '0 6px 18px rgba(30,25,15,0.12), 0 1px 2px rgba(30,25,15,0.06)',
    '--shadow-lg': dark
      ? '0 24px 64px rgba(0,0,0,0.55), 0 4px 14px rgba(0,0,0,0.4)'
      : '0 24px 64px rgba(30,25,15,0.22), 0 4px 14px rgba(30,25,15,0.10)',
    '--overlay': dark ? 'rgba(4,5,9,0.58)' : 'rgba(25,22,30,0.32)',
    '--scrollbar': dark ? 'rgba(255,255,255,0.14)' : 'rgba(20,15,10,0.18)',
    '--scrollbar-hover': dark ? 'rgba(255,255,255,0.24)' : 'rgba(20,15,10,0.30)',
    '--hl-bg': `color-mix(in srgb, ${t.warning} 32%, transparent)`,
    '--hl-text': 'inherit',
    '--kbd-bg': `color-mix(in srgb, ${t.text} 9%, transparent)`,
    '--kbd-border': `color-mix(in srgb, ${t.text} 14%, transparent)`
  }
}

export const TAG_COLORS = [
  { name: 'Indigo', value: '#5b6ee1' },
  { name: 'Magenta', value: '#c73e9b' },
  { name: 'Amber', value: '#c97a16' },
  { name: 'Emerald', value: '#2f9e6e' },
  { name: 'Teal', value: '#0f8f96' },
  { name: 'Red', value: '#d0454c' },
  { name: 'Violet', value: '#7b52d3' },
  { name: 'Slate', value: '#64748b' },
  { name: 'Orange', value: '#d1602a' },
  { name: 'Cyan', value: '#1f8fb3' }
]

export const STATUS_ORDER: NoteStatus[] = ['active', 'onHold', 'completed', 'dropped']

export const STATUS_LABELS: Record<NoteStatus, string> = {
  none: 'No status',
  active: 'Active',
  onHold: 'On Hold',
  completed: 'Completed',
  dropped: 'Dropped'
}

export const EDITOR_FONTS: Record<Settings['editorFont'], string> = {
  mono: '"JetBrains Mono", "SF Mono", "Menlo", "Monaco", "Cascadia Code", "Fira Code", ui-monospace, monospace',
  sans: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, Helvetica, Arial, sans-serif',
  serif: '"Iowan Old Style", "Charter", "Georgia", "Cambria", "Times New Roman", serif'
}
