import type { ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { AlertTriangle, CheckCircle2, Info, X } from 'lucide-react'
import { useStore } from '../store/useStore'
import { cx } from './ui'

/** Bottom-right stack of transient notifications with optional action buttons. */
export function Toasts(): ReactNode {
  const toasts = useStore((s) => s.toasts)
  if (toasts.length === 0) return null

  return createPortal(
    <div className="toasts" aria-live="polite" aria-atomic="false">
      {toasts.map((t) => (
        <div key={t.id} className={cx('toast', `is-${t.kind}`)} role="status">
          <span className="toast-icon">
            {t.kind === 'success' ? <CheckCircle2 size={16} /> : t.kind === 'error' ? <AlertTriangle size={16} /> : <Info size={16} />}
          </span>
          <span className="toast-message">{t.message}</span>
          {t.actionLabel && (
            <button
              type="button"
              className="toast-action"
              onClick={() => {
                useStore.getState().dismissToast(t.id)
                t.onAction?.()
              }}
            >
              {t.actionLabel}
            </button>
          )}
          <button
            type="button"
            className="toast-close"
            aria-label="Dismiss notification"
            title="Dismiss"
            onClick={() => useStore.getState().dismissToast(t.id)}
          >
            <X size={13} />
          </button>
        </div>
      ))}
    </div>,
    document.body
  )
}
