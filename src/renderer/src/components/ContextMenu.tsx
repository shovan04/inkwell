import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { Check } from 'lucide-react'
import { useStore } from '../store/useStore'
import { cx } from './ui'
import type { MenuItemDef } from '../types'

function isNavigable(item: MenuItemDef): boolean {
  return !item.separator && !item.swatches && !item.disabled
}

function MenuInner({ x, y, items }: { x: number; y: number; items: MenuItemDef[] }): ReactNode {
  const ref = useRef<HTMLDivElement>(null)
  const [pos, setPos] = useState<{ left: number; top: number }>({ left: x, top: y })
  const [active, setActive] = useState(-1)
  const firstSwatch = useMemo(() => items.find((i) => i.swatches)?.swatchActive ?? null, [items])
  const [activeColor, setActiveColor] = useState<string | null>(firstSwatch)

  // Reset highlight state whenever a new menu is opened.
  useEffect(() => {
    setActive(-1)
    setActiveColor(items.find((i) => i.swatches)?.swatchActive ?? null)
  }, [items])

  // Keep the menu inside the window: flip left/up when it would overflow.
  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return
    const margin = 8
    const rect = el.getBoundingClientRect()
    let left = x
    let top = y
    if (left + rect.width > window.innerWidth - margin) left = x - rect.width
    if (top + rect.height > window.innerHeight - margin) top = y - rect.height
    left = Math.max(margin, Math.min(left, window.innerWidth - margin - rect.width))
    top = Math.max(margin, Math.min(top, window.innerHeight - margin - rect.height))
    setPos({ left, top })
  }, [x, y, items])

  useEffect(() => {
    const onDown = (e: MouseEvent): void => {
      if (ref.current && !ref.current.contains(e.target as Node)) useStore.getState().closeMenu()
    }
    const onScroll = (e: Event): void => {
      if (ref.current && e.target instanceof Node && ref.current.contains(e.target)) return
      useStore.getState().closeMenu()
    }
    const onResize = (): void => useStore.getState().closeMenu()
    const onBlur = (): void => useStore.getState().closeMenu()
    window.addEventListener('mousedown', onDown, true)
    window.addEventListener('scroll', onScroll, true)
    window.addEventListener('resize', onResize)
    window.addEventListener('blur', onBlur)
    return () => {
      window.removeEventListener('mousedown', onDown, true)
      window.removeEventListener('scroll', onScroll, true)
      window.removeEventListener('resize', onResize)
      window.removeEventListener('blur', onBlur)
    }
  }, [])

  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.key === 'Escape') {
        e.preventDefault()
        e.stopPropagation()
        useStore.getState().closeMenu()
        return
      }
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Home' || e.key === 'End') {
        e.preventDefault()
        e.stopPropagation()
        const indices: number[] = []
        items.forEach((it, i) => {
          if (isNavigable(it)) indices.push(i)
        })
        if (indices.length === 0) return
        if (e.key === 'Home') {
          setActive(indices[0])
          return
        }
        if (e.key === 'End') {
          setActive(indices[indices.length - 1])
          return
        }
        const current = indices.indexOf(active)
        let next: number
        if (current === -1) next = e.key === 'ArrowDown' ? 0 : indices.length - 1
        else next = (current + (e.key === 'ArrowDown' ? 1 : -1) + indices.length) % indices.length
        setActive(indices[next])
        return
      }
      if (e.key === 'Enter' || e.key === ' ') {
        if (active < 0) return
        const item = items[active]
        if (!item || !isNavigable(item)) return
        e.preventDefault()
        e.stopPropagation()
        useStore.getState().closeMenu()
        item.onClick?.()
      }
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  }, [items, active])

  return (
    <div
      ref={ref}
      className="menu"
      role="menu"
      style={{ left: pos.left, top: pos.top }}
      onContextMenu={(e) => e.preventDefault()}
    >
      {items.map((item, i) => {
        if (item.separator) return <div key={`sep:${i}`} className="menu-sep" role="separator" />
        if (item.swatches) {
          return (
            <div key={`swatches:${i}`} className="menu-swatches" role="group" aria-label="Color">
              {item.swatches.map((color) => (
                <button
                  key={color}
                  type="button"
                  className={cx('menu-swatch', activeColor === color && 'is-active')}
                  style={{ background: color }}
                  title={color}
                  aria-label={`Set color ${color}`}
                  aria-pressed={activeColor === color}
                  onClick={() => {
                    setActiveColor(color)
                    item.onSwatch?.(color)
                  }}
                >
                  {activeColor === color && <Check size={12} strokeWidth={3} />}
                </button>
              ))}
            </div>
          )
        }
        const Icon = item.icon
        return (
          <button
            key={`${item.label ?? 'item'}:${i}`}
            type="button"
            role="menuitem"
            disabled={item.disabled}
            className={cx(
              'menu-item',
              item.danger && 'is-danger',
              item.disabled && 'is-disabled',
              active === i && 'is-active'
            )}
            onMouseEnter={() => {
              if (!item.disabled) setActive(i)
            }}
            onMouseLeave={() => {
              if (active === i) setActive(-1)
            }}
            onClick={() => {
              if (item.disabled) return
              useStore.getState().closeMenu()
              item.onClick?.()
            }}
          >
            <span className="menu-item-icon">
              {Icon ? <Icon size={15} strokeWidth={1.8} /> : item.dotColor ? <span className="menu-dot" style={{ background: item.dotColor }} /> : null}
            </span>
            <span className="menu-item-label">{item.label}</span>
            {item.checked && <Check size={14} className="menu-item-check" strokeWidth={2.2} />}
            {item.hint && <span className="menu-item-hint">{item.hint}</span>}
          </button>
        )
      })}
    </div>
  )
}

/** App-wide context menu. Opened through `useStore.openMenu({ x, y, items })`. */
export function ContextMenu(): ReactNode {
  const menu = useStore((s) => s.menu)
  if (!menu) return null
  return createPortal(<MenuInner x={menu.x} y={menu.y} items={menu.items} />, document.body)
}
