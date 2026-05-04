export type UsageEndpointMode = 'auto' | 'api-codex-usage' | 'backend-wham-usage'

export type Settings = {
  codexBinaryPath: string
  usageEndpointMode: UsageEndpointMode
  defaultLaunchMode: 'external-terminal'
  showRawJson: boolean
  syncSelectedProfileToDefaultCodexHome: boolean
}

export type SettingsInput = Partial<Settings>
