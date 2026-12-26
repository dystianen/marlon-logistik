import { formatDate, todayIso } from './date'

/** "baru saja", "5 mnt lalu", "3 jam lalu", "kemarin", else the date. */
export function relativeTime(iso: string, now = new Date()): string {
  const then = new Date(iso)
  const secs = Math.max(0, (now.getTime() - then.getTime()) / 1000)
  if (secs < 60) return 'baru saja'
  if (secs < 3600) return `${Math.floor(secs / 60)} mnt lalu`
  const dayThen = todayIso(then)
  if (secs < 86_400 && dayThen === todayIso(now)) return `${Math.floor(secs / 3600)} jam lalu`
  const yesterday = new Date(now)
  yesterday.setDate(now.getDate() - 1)
  if (dayThen === todayIso(yesterday)) return 'kemarin'
  if (secs < 86_400) return `${Math.floor(secs / 3600)} jam lalu`
  return formatDate(dayThen)
}
