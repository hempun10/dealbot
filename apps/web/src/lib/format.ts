import { formatDistanceToNowStrict } from 'date-fns'

/** 52000 -> "Rs 52,000" */
export function rupees(amount: number | null | undefined): string {
  return amount == null ? '—' : `Rs ${amount.toLocaleString('en-IN')}`
}

/** Unix seconds -> "3 min ago" / "in 2 hours" */
export function isPast(seconds: number | null | undefined): boolean {
  return seconds != null && seconds * 1000 < Date.now()
}

export function relative(seconds: number | null | undefined): string {
  return seconds == null ? '—' : formatDistanceToNowStrict(seconds * 1000, { addSuffix: true })
}

/** Unix seconds -> "3m" / "2h" / "5d", for dense list columns */
export function short(seconds: number | null | undefined): string {
  if (seconds == null) return '—'
  const minutes = Math.max(0, Math.round((Date.now() / 1000 - seconds) / 60))
  if (minutes < 60) return `${minutes}m`
  if (minutes < 60 * 24) return `${Math.round(minutes / 60)}h`
  return `${Math.round(minutes / 1440)}d`
}

/** "reserve_and_alert" -> "reserve and alert" */
export function label(value: string | null | undefined): string {
  return value ? value.replaceAll('_', ' ') : '—'
}

/** 0.734 -> "73%" */
export function percent(value: number | null | undefined): string {
  return value == null ? '—' : `${Math.round(value * 100)}%`
}

/** "Ram Bahadur" -> "RB" */
export function initials(name: string | null | undefined): string {
  const words = (name ?? '?').trim().split(/\s+/)
  return words.slice(0, 2).map((word) => word[0]?.toUpperCase() ?? '').join('') || '?'
}

/** Case-insensitive match of a search box against some fields. */
export function matches(query: string, ...fields: (string | null | undefined)[]): boolean {
  const q = query.trim().toLowerCase()
  return !q || fields.some((field) => field?.toLowerCase().includes(q))
}
