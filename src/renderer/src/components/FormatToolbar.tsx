import type { ReactNode } from 'react'
import {
  Bold,
  Code,
  Heading1,
  Heading2,
  Heading3,
  Italic,
  Link as LinkIcon,
  List,
  ListOrdered,
  ListTodo,
  Minus,
  Quote,
  Redo2,
  SquareCode,
  Strikethrough,
  Undo2
} from 'lucide-react'
import { redo, undo } from '@codemirror/commands'
import { applyFormat, getActiveEditorView, type FormatKind } from '../lib/editorBridge'
import { shortcutLabel } from '../lib/shortcuts'
import { cx } from './ui'

interface Tool {
  kind: FormatKind | 'undo' | 'redo'
  icon: ReactNode
  label: string
  commandId?: string
}

const GROUPS: Tool[][] = [
  [
    { kind: 'undo', icon: <Undo2 size={15} />, label: 'Undo' },
    { kind: 'redo', icon: <Redo2 size={15} />, label: 'Redo' }
  ],
  [
    { kind: 'bold', icon: <Bold size={15} />, label: 'Bold', commandId: 'editor:bold' },
    { kind: 'italic', icon: <Italic size={15} />, label: 'Italic', commandId: 'editor:italic' },
    { kind: 'strike', icon: <Strikethrough size={15} />, label: 'Strikethrough', commandId: 'editor:strike' },
    { kind: 'code', icon: <Code size={15} />, label: 'Inline code', commandId: 'editor:code' }
  ],
  [
    { kind: 'h1', icon: <Heading1 size={16} />, label: 'Heading 1', commandId: 'editor:h1' },
    { kind: 'h2', icon: <Heading2 size={16} />, label: 'Heading 2', commandId: 'editor:h2' },
    { kind: 'h3', icon: <Heading3 size={16} />, label: 'Heading 3', commandId: 'editor:h3' }
  ],
  [
    { kind: 'ul', icon: <List size={16} />, label: 'Bullet list', commandId: 'editor:ul' },
    { kind: 'ol', icon: <ListOrdered size={16} />, label: 'Numbered list', commandId: 'editor:ol' },
    { kind: 'task', icon: <ListTodo size={16} />, label: 'Task list', commandId: 'editor:task' }
  ],
  [
    { kind: 'quote', icon: <Quote size={15} />, label: 'Blockquote', commandId: 'editor:quote' },
    { kind: 'codeblock', icon: <SquareCode size={15} />, label: 'Code block', commandId: 'editor:codeblock' },
    { kind: 'link', icon: <LinkIcon size={15} />, label: 'Link', commandId: 'editor:link' },
    { kind: 'hr', icon: <Minus size={16} />, label: 'Horizontal rule' }
  ]
]

/** Formatting toolbar shown above the Markdown editor. Buttons act on the active CodeMirror view and keep focus. */
export function FormatToolbar(): ReactNode {
  const run = (tool: Tool): void => {
    const view = getActiveEditorView()
    if (tool.kind === 'undo') {
      if (view) {
        undo(view)
        view.focus()
      }
      return
    }
    if (tool.kind === 'redo') {
      if (view) {
        redo(view)
        view.focus()
      }
      return
    }
    applyFormat(tool.kind)
  }

  return (
    <div className="format-toolbar no-drag" role="toolbar" aria-label="Formatting">
      {GROUPS.map((group, gi) => (
        <div className="format-group" key={gi}>
          {group.map((tool) => {
            const shortcut = tool.commandId ? shortcutLabel(tool.commandId) : undefined
            return (
              <button
                key={tool.kind}
                type="button"
                className={cx('format-btn')}
                title={shortcut ? `${tool.label} (${shortcut})` : tool.label}
                aria-label={tool.label}
                // Keep focus (and the editor selection) intact while clicking toolbar buttons.
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => run(tool)}
              >
                {tool.icon}
              </button>
            )
          })}
        </div>
      ))}
    </div>
  )
}
