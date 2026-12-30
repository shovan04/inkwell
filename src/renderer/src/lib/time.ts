const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

const DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday']
const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December'
]

/** Compact, Inkdrop-style relative label for the note list ("5 min", "2 hours", "yesterday", "3 days", "Dec 12"). */
export function formatListDate(ts: number, now = Date.now()): string {
  const diff = Math.max(0, now - ts)
  if (diff < MINUTE) return 'just now'
  if (diff < HOUR) return `${Math.floor(diff / MINUTE)} min`
  if (diff < DAY) {
    const h = Math.floor(diff / HOUR)
    return `${h} hour${h === 1 ? '' : 's'}`
  }
  if (diff < 2 * DAY) return 'yesterday'
  if (diff < 7 * DAY) return `${Math.floor(diff / DAY)} days`
  const d = new Date(ts)
  const n = new Date(now)
  if (d.getFullYear() === n.getFullYear()) {
    return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
  }
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' })
}

export function formatDateTime(ts: number): string {
  return new Date(ts).toLocaleString(undefined, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  })
}

export function formatDate(ts: number): string {
  return new Date(ts).toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })
}

export function formatClock(ts: number): string {
  const d = new Date(ts)
  const p = (n: number): string => String(n).padStart(2, '0')
  return `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}

/** Tiny strftime for template date formats (%Y %m %d %H %M %A %B %b %e %I %p %S %F %%, with - for no padding). */
export function strftime(date: Date, fmt: string): string {
  const pad = (n: number): string => String(n).padStart(2, '0')
  return fmt.replace(/%(-?)([a-zA-Z%])/g, (match, dash: string, code: string) => {
    let v: string
    switch (code) {
      case 'Y':
        v = String(date.getFullYear())
        break
      case 'y':
        v = pad(date.getFullYear() % 100)
        break
      case 'm':
        v = pad(date.getMonth() + 1)
        break
      case 'd':
        v = pad(date.getDate())
        break
      case 'e':
        v = String(date.getDate())
        break
      case 'H':
        v = pad(date.getHours())
        break
      case 'I':
        v = pad(date.getHours() % 12 || 12)
        break
      case 'M':
        v = pad(date.getMinutes())
        break
      case 'S':
        v = pad(date.getSeconds())
        break
      case 'p':
        v = date.getHours() < 12 ? 'AM' : 'PM'
        break
      case 'A':
        v = DAYS[date.getDay()]
        break
      case 'a':
        v = DAYS[date.getDay()].slice(0, 3)
        break
      case 'B':
        v = MONTHS[date.getMonth()]
        break
      case 'b':
        v = MONTHS[date.getMonth()].slice(0, 3)
        break
      case 'F':
        v = `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
        break
      case '%':
        return '%'
      default:
        return match
    }
    return dash ? String(parseInt(v, 10)) : v
  })
}
