import { invoke } from '@tauri-apps/api/core'
import type { CommandResult, LoginStatus, Profile, ProfileInput, UsageSnapshot } from '../types/profile'
import type { Settings, SettingsInput } from '../types/settings'

type BackendError = {
  code?: string
  message?: string
  details?: string
}

export class ApiError extends Error {
  code: string
  details?: string

  constructor(error: BackendError | unknown) {
    const payload = typeof error === 'object' && error !== null ? (error as BackendError) : {}
    super(payload.message ?? 'Something went wrong.')
    this.code = payload.code ?? 'unknown_error'
    this.details = payload.details
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args)
  } catch (error) {
    throw new ApiError(error)
  }
}

export const api = {
  listProfiles: () => call<Profile[]>('list_profiles'),
  createProfile: (input: ProfileInput) => call<Profile>('create_profile', { input }),
  updateProfile: (id: string, input: ProfileInput) => call<Profile>('update_profile', { id, input }),
  deleteProfile: (id: string) => call<CommandResult>('delete_profile', { id }),
  checkLoginStatus: (id: string) => call<LoginStatus>('check_login_status', { id }),
  loginProfile: (id: string, mode: 'browser' | 'device_auth') => call<CommandResult>('login_profile', { id, mode }),
  refreshUsage: (id: string) => call<UsageSnapshot>('refresh_usage', { id }),
  refreshAllUsage: () => call<Profile[]>('refresh_all_usage'),
  setDefaultProfile: (id: string) => call<Profile>('set_default_profile', { id }),
  launchCodexWithProfile: (id: string) => call<CommandResult>('launch_codex_with_profile', { id }),
  openProfileFolder: (id: string) => call<CommandResult>('open_profile_folder', { id }),
  getSettings: () => call<Settings>('get_settings'),
  updateSettings: (input: SettingsInput) => call<Settings>('update_settings', { input }),
}
