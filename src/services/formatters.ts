import type { LoginStatus, Profile, UsageWindow } from '../types/profile'

export function formatStatus(status?: LoginStatus) {
  if (status === 'logged_in') return 'Logged in'
  if (status === 'not_logged_in') return 'Not logged in'
  return 'Unknown'
}

export function statusTone(status?: LoginStatus) {
  if (status === 'logged_in') return 'good'
  if (status === 'not_logged_in') return 'bad'
  return 'muted'
}

export function formatDateTime(value?: string) {
  if (!value) return 'Not available'
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return 'Not available'
  return new Intl.DateTimeFormat(undefined, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  }).format(date)
}

export function formatReset(window?: UsageWindow) {
  return window?.resetAtIso ? `Resets: ${formatDateTime(window.resetAtIso)}` : 'Resets: Not available'
}

export function usageText(window?: UsageWindow) {
  if (window?.usedPercent === undefined || window.remainingPercent === undefined) return 'Not available'
  return `${Math.round(window.usedPercent)}% used · ${Math.round(window.remainingPercent)}% left`
}

export function isStale(profile: Profile) {
  if (!profile.lastUsageFetchAt) return false
  return Date.now() - new Date(profile.lastUsageFetchAt).getTime() > 10 * 60 * 1000
}

export function launchCommand(profile: Profile, binary = 'codex') {
  const isWindows = navigator.userAgent.toLowerCase().includes('windows')
  if (isWindows) return `$env:CODEX_HOME="${profile.codexHomePath}"; ${binary}`
  return `CODEX_HOME="${profile.codexHomePath}" ${binary}`
}
