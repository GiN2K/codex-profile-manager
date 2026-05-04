export type LoginStatus = 'logged_in' | 'not_logged_in' | 'unknown'

export type UsageWindow = {
  usedPercent?: number
  remainingPercent?: number
  limitWindowSeconds?: number
  resetAt?: number
  resetAtIso?: string
  label: string
}

export type UsageSnapshot = {
  planType?: string
  primaryWindow?: UsageWindow
  secondaryWindow?: UsageWindow
  credits?: {
    hasCredits?: boolean
    unlimited?: boolean
    balance?: string
  }
  codeReviewRateLimit?: unknown
  raw?: unknown
  source: 'codex-internal-usage-endpoint' | 'unavailable'
  warning?: string
}

export type Profile = {
  id: string
  displayName: string
  codexHomePath: string
  createdAt: string
  updatedAt: string
  manualPlanLabel?: string
  manualRenewalDate?: string
  notes?: string
  isActiveDefault?: boolean
  lastLoginStatus?: LoginStatus
  lastUsageFetchAt?: string
  lastUsage?: UsageSnapshot
  lastError?: string
}

export type ProfileInput = {
  displayName: string
  manualPlanLabel?: string
  manualRenewalDate?: string
  notes?: string
}

export type CommandResult = {
  success: boolean
  message: string
  command?: string
  details?: string
}
