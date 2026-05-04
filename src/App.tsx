import { useEffect, useMemo, useState } from 'react'
import { Info, Plus, RefreshCw, Settings as SettingsIcon, Sparkles } from 'lucide-react'
import clsx from 'clsx'
import { ProfileCard } from './components/ProfileCard'
import { ProfileFormModal } from './components/ProfileFormModal'
import { SettingsModal } from './components/SettingsModal'
import { ErrorBanner } from './components/ErrorBanner'
import { ApiError, api } from './services/tauriApi'
import type { CommandResult, Profile, ProfileInput } from './types/profile'
import type { Settings } from './types/settings'

type View = 'dashboard' | 'about'
type BusyMap = Record<string, string | undefined>

const boundaryText =
  'This tool is a local profile manager. It does not automatically rotate accounts, does not bypass limits, and does not share credentials. Usage data is best-effort and based on the current Codex client behavior, which may change.'

export default function App() {
  const [profiles, setProfiles] = useState<Profile[]>([])
  const [settings, setSettings] = useState<Settings>()
  const [view, setView] = useState<View>('dashboard')
  const [error, setError] = useState<ApiError | null>(null)
  const [notice, setNotice] = useState<CommandResult | null>(null)
  const [formOpen, setFormOpen] = useState(false)
  const [settingsOpen, setSettingsOpen] = useState(false)
  const [editing, setEditing] = useState<Profile | undefined>()
  const [busy, setBusy] = useState<BusyMap>({})
  const [refreshingAll, setRefreshingAll] = useState(false)

  useEffect(() => {
    void load()
  }, [])

  const sortedProfiles = useMemo(
    () => [...profiles].sort((a, b) => Number(Boolean(b.isActiveDefault)) - Number(Boolean(a.isActiveDefault)) || a.displayName.localeCompare(b.displayName)),
    [profiles],
  )

  async function load() {
    try {
      const [profileList, appSettings] = await Promise.all([api.listProfiles(), api.getSettings()])
      setProfiles(profileList)
      setSettings(appSettings)
    } catch (err) {
      setError(new ApiError(err))
    }
  }

  async function runProfileAction(profile: Profile, action: string, task: () => Promise<unknown>) {
    setBusy((current) => ({ ...current, [profile.id]: action }))
    setError(null)
    try {
      const result = await task()
      if (isCommandResult(result)) setNotice(result)
      await load()
    } catch (err) {
      setError(new ApiError(err))
    } finally {
      setBusy((current) => ({ ...current, [profile.id]: undefined }))
    }
  }

  async function saveProfile(input: ProfileInput) {
    setError(null)
    try {
      if (editing) await api.updateProfile(editing.id, input)
      else await api.createProfile(input)
      await load()
    } catch (err) {
      setError(new ApiError(err))
      throw err
    }
  }

  async function saveSettings(input: Partial<Settings>) {
    setError(null)
    try {
      setSettings(await api.updateSettings(input))
    } catch (err) {
      setError(new ApiError(err))
      throw err
    }
  }

  async function refreshAll() {
    setRefreshingAll(true)
    setError(null)
    try {
      setProfiles(await api.refreshAllUsage())
    } catch (err) {
      setError(new ApiError(err))
    } finally {
      setRefreshingAll(false)
    }
  }

  return (
    <main className="min-h-screen overflow-hidden bg-slate-950 text-slate-100">
      <div className="pointer-events-none fixed inset-0 bg-[radial-gradient(circle_at_20%_10%,rgba(45,212,191,0.22),transparent_30%),radial-gradient(circle_at_80%_0%,rgba(251,191,36,0.13),transparent_32%),linear-gradient(135deg,rgba(15,23,42,0.2),rgba(2,6,23,1))]" />
      <div className="relative flex min-h-screen">
        <aside className="hidden w-80 shrink-0 border-r border-white/10 bg-slate-950/55 p-5 backdrop-blur-xl lg:block">
          <div className="flex items-center gap-3">
            <div className="grid h-11 w-11 place-items-center rounded-2xl bg-cyan-300 text-slate-950 shadow-glow">
              <Sparkles className="h-5 w-5" />
            </div>
            <div>
              <p className="font-semibold text-white">Codex Profile Manager</p>
              <p className="text-xs text-slate-500">Manual CODEX_HOME profiles</p>
            </div>
          </div>

          <nav className="mt-8 space-y-2">
            <button className={clsx('side-link', view === 'dashboard' && 'side-link-active')} onClick={() => setView('dashboard')}>
              Dashboard
            </button>
            <button className={clsx('side-link', view === 'about' && 'side-link-active')} onClick={() => setView('about')}>
              About & boundary
            </button>
          </nav>

          <div className="mt-8">
            <p className="px-3 text-xs uppercase tracking-[0.25em] text-slate-600">Profiles</p>
            <div className="mt-3 space-y-2">
              {sortedProfiles.map((profile) => (
                <button key={profile.id} className="w-full rounded-2xl px-3 py-3 text-left text-sm text-slate-300 hover:bg-white/8">
                  <span className="block truncate font-medium text-slate-100">{profile.displayName}</span>
                  <span className="mt-1 block truncate text-xs text-slate-500">{profile.isActiveDefault ? 'App default' : profile.lastLoginStatus ?? 'unknown'}</span>
                </button>
              ))}
            </div>
          </div>
        </aside>

        <section className="flex min-w-0 flex-1 flex-col">
          <header className="sticky top-0 z-30 border-b border-white/10 bg-slate-950/55 px-5 py-4 backdrop-blur-xl">
            <div className="flex flex-wrap items-center justify-between gap-4">
              <div>
                <p className="text-xs uppercase tracking-[0.35em] text-cyan-200/70">Local only · no telemetry</p>
                <h1 className="mt-2 text-3xl font-semibold text-white">Codex Profile Manager</h1>
              </div>
              <div className="flex flex-wrap gap-2">
                <button className="btn-secondary lg:hidden" onClick={() => setView(view === 'about' ? 'dashboard' : 'about')}>
                  <Info className="h-4 w-4" /> {view === 'about' ? 'Dashboard' : 'About'}
                </button>
                <button className="btn-secondary" onClick={() => setSettingsOpen(true)}>
                  <SettingsIcon className="h-4 w-4" /> Settings
                </button>
                <button className="btn-secondary" onClick={refreshAll} disabled={refreshingAll || profiles.length === 0}>
                  <RefreshCw className={clsx('h-4 w-4', refreshingAll && 'animate-spin')} /> Refresh all
                </button>
                <button className="btn-primary" onClick={() => { setEditing(undefined); setFormOpen(true) }}>
                  <Plus className="h-4 w-4" /> Add profile
                </button>
              </div>
            </div>
          </header>

          <div className="flex-1 space-y-5 p-5">
            {error ? <ErrorBanner message={error.message} details={error.details} onDismiss={() => setError(null)} /> : null}
            {notice ? (
              <div className="rounded-3xl border border-cyan-300/25 bg-cyan-300/10 p-4 text-cyan-50 shadow-soft">
                <p className="font-semibold">{notice.message}</p>
                {notice.command ? <code className="mt-2 block rounded-2xl bg-slate-950/60 p-3 text-sm text-cyan-100">{notice.command}</code> : null}
                {notice.details ? <p className="mt-2 text-sm text-cyan-100/80">{notice.details}</p> : null}
              </div>
            ) : null}

            {view === 'about' ? (
              <About />
            ) : sortedProfiles.length === 0 ? (
              <EmptyState onAdd={() => { setEditing(undefined); setFormOpen(true) }} />
            ) : (
              <div className="grid gap-5 xl:grid-cols-2 2xl:grid-cols-3">
                {sortedProfiles.map((profile) => (
                  <ProfileCard
                    key={profile.id}
                    profile={profile}
                    settings={settings}
                    busy={busy[profile.id] as never}
                    onLogin={() => runProfileAction(profile, 'login', () => api.loginProfile(profile.id, 'browser'))}
                    onDeviceLogin={() => runProfileAction(profile, 'device', () => api.loginProfile(profile.id, 'device_auth'))}
                    onStatus={() => runProfileAction(profile, 'status', () => api.checkLoginStatus(profile.id))}
                    onRefreshUsage={() => runProfileAction(profile, 'usage', () => api.refreshUsage(profile.id))}
                    onLaunch={() => runProfileAction(profile, 'launch', () => api.launchCodexWithProfile(profile.id))}
                    onDefault={() => runProfileAction(profile, 'default', () => api.setDefaultProfile(profile.id))}
                    onFolder={() => runProfileAction(profile, 'folder', () => api.openProfileFolder(profile.id))}
                    onEdit={() => { setEditing(profile); setFormOpen(true) }}
                    onDelete={() => {
                      if (confirm(`Delete "${profile.displayName}"? This deletes local cached credentials for this profile, including auth.json if present.`)) {
                        void runProfileAction(profile, 'delete', () => api.deleteProfile(profile.id))
                      }
                    }}
                  />
                ))}
              </div>
            )}
          </div>
        </section>
      </div>

      <ProfileFormModal key={`${formOpen}-${editing?.id ?? 'new'}`} open={formOpen} profile={editing} onClose={() => setFormOpen(false)} onSubmit={saveProfile} />
      <SettingsModal key={`${settingsOpen}-${settings?.codexBinaryPath ?? 'codex'}-${settings?.showRawJson ?? false}`} open={settingsOpen} settings={settings} onClose={() => setSettingsOpen(false)} onSubmit={saveSettings} />
    </main>
  )
}

function EmptyState({ onAdd }: { onAdd: () => void }) {
  return (
    <div className="grid min-h-[55vh] place-items-center rounded-[2rem] border border-dashed border-white/15 bg-white/[0.03] p-8 text-center">
      <div className="max-w-md">
        <div className="mx-auto grid h-16 w-16 place-items-center rounded-3xl bg-cyan-300/15 text-cyan-100">
          <Plus className="h-7 w-7" />
        </div>
        <h2 className="mt-5 text-2xl font-semibold text-white">No profiles yet. Add your first Codex profile.</h2>
        <p className="mt-3 text-slate-400">Each profile gets an isolated CODEX_HOME with file-based auth enabled. You manually choose which profile to launch.</p>
        <button className="btn-primary mx-auto mt-6" onClick={onAdd}>
          <Plus className="h-4 w-4" /> Add profile
        </button>
      </div>
    </div>
  )
}

function About() {
  return (
    <div className="rounded-[2rem] border border-white/10 bg-slate-900/72 p-6 shadow-soft">
      <div className="flex items-start gap-4">
        <div className="grid h-12 w-12 place-items-center rounded-2xl bg-cyan-300/15 text-cyan-100">
          <Info className="h-6 w-6" />
        </div>
        <div>
          <h2 className="text-2xl font-semibold text-white">About this tool</h2>
          <p className="mt-3 max-w-3xl text-slate-300">{boundaryText}</p>
          <div className="mt-6 grid gap-4 md:grid-cols-3">
            <Panel title="Local storage" body="Profiles live in the app data directory. Credentials stay in each profile codex-home auth.json." />
            <Panel title="Manual switching" body="Launching Codex sets CODEX_HOME for the profile you selected. No automatic rotation or silent switching." />
            <Panel title="Best-effort usage" body="Usage calls mirror current Codex client behavior and may break if internal endpoints change." />
          </div>
        </div>
      </div>
    </div>
  )
}

function Panel({ title, body }: { title: string; body: string }) {
  return (
    <div className="rounded-3xl border border-white/10 bg-slate-950/40 p-4">
      <p className="font-semibold text-white">{title}</p>
      <p className="mt-2 text-sm text-slate-400">{body}</p>
    </div>
  )
}

function isCommandResult(value: unknown): value is CommandResult {
  return typeof value === 'object' && value !== null && 'success' in value && 'message' in value
}
