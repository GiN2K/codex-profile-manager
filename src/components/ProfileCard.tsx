import { Copy, ExternalLink, FolderOpen, KeyRound, Pencil, RefreshCw, ShieldCheck, Star, Trash2 } from 'lucide-react'
import clsx from 'clsx'
import type { Profile } from '../types/profile'
import type { Settings } from '../types/settings'
import { formatDateTime, formatStatus, isStale, launchCommand, statusTone } from '../services/formatters'
import { UsageBar } from './UsageBar'

type BusyAction =
  | 'login'
  | 'device'
  | 'status'
  | 'usage'
  | 'launch'
  | 'default'
  | 'folder'
  | 'delete'

type Props = {
  profile: Profile
  settings?: Settings
  busy?: BusyAction
  onLogin: () => void
  onDeviceLogin: () => void
  onStatus: () => void
  onRefreshUsage: () => void
  onLaunch: () => void
  onDefault: () => void
  onFolder: () => void
  onEdit: () => void
  onDelete: () => void
}

export function ProfileCard({
  profile,
  settings,
  busy,
  onLogin,
  onDeviceLogin,
  onStatus,
  onRefreshUsage,
  onLaunch,
  onDefault,
  onFolder,
  onEdit,
  onDelete,
}: Props) {
  const usage = profile.lastUsage
  const command = launchCommand(profile, settings?.codexBinaryPath)
  const canRefreshUsage = profile.lastLoginStatus === 'logged_in'

  return (
    <article className="group rounded-[2rem] border border-white/10 bg-slate-900/72 p-5 shadow-soft backdrop-blur-xl transition hover:-translate-y-1 hover:border-cyan-200/35">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="truncate text-xl font-semibold text-white">{profile.displayName}</h3>
            {profile.isActiveDefault ? <Badge tone="active">Default</Badge> : null}
            {isStale(profile) ? <Badge tone="stale">Stale</Badge> : null}
          </div>
          <p className="mt-1 truncate text-xs text-slate-500">{profile.codexHomePath}</p>
        </div>
        <button className="icon-btn" onClick={onEdit} aria-label="Edit profile">
          <Pencil className="h-4 w-4" />
        </button>
      </div>

      <div className="mt-5 grid gap-3 sm:grid-cols-3">
        <Metric label="Login" value={formatStatus(profile.lastLoginStatus)} tone={statusTone(profile.lastLoginStatus)} />
        <Metric label="Plan" value={usage?.planType ?? profile.manualPlanLabel ?? 'Not available'} />
        <Metric label="Refreshed" value={formatDateTime(profile.lastUsageFetchAt)} />
      </div>

      <div className="mt-5 space-y-4">
        <UsageBar title="Primary usage" window={usage?.primaryWindow} />
        <UsageBar title="Weekly usage" window={usage?.secondaryWindow} />
      </div>

      <div className="mt-5 rounded-3xl bg-white/[0.035] p-4 text-sm text-slate-300">
        <div className="flex flex-wrap gap-3">
          <span>Credits: {usage?.credits?.unlimited ? 'Unlimited' : usage?.credits?.balance ?? 'Not available'}</span>
          {profile.manualRenewalDate ? <span>Renewal: {profile.manualRenewalDate}</span> : null}
        </div>
        {usage?.warning ? <p className="mt-2 text-amber-100/85">{usage.warning}</p> : null}
        {profile.lastError ? <p className="mt-2 text-rose-100/90">{profile.lastError}</p> : null}
        {profile.notes ? <p className="mt-2 text-slate-400">{profile.notes}</p> : null}
        {settings?.showRawJson && usage?.raw ? (
          <details className="mt-3 text-xs">
            <summary className="cursor-pointer text-cyan-200">Raw usage JSON</summary>
            <pre className="mt-2 max-h-44 overflow-auto rounded-2xl bg-slate-950/70 p-3">{JSON.stringify(usage.raw, null, 2)}</pre>
          </details>
        ) : null}
      </div>

      <div className="mt-5 flex items-center gap-2 rounded-2xl border border-white/10 bg-slate-950/50 p-2 text-xs text-slate-400">
        <code className="min-w-0 flex-1 truncate">{command}</code>
        <button className="icon-btn" onClick={() => navigator.clipboard.writeText(command)} title="Copy launch command">
          <Copy className="h-4 w-4" />
        </button>
      </div>

      <div className="mt-5 grid grid-cols-2 gap-2 xl:grid-cols-3">
        <Action busy={busy === 'login'} onClick={onLogin} icon={<KeyRound />}>Login</Action>
        <Action busy={busy === 'device'} onClick={onDeviceLogin} icon={<ShieldCheck />}>Device auth</Action>
        <Action busy={busy === 'status'} onClick={onStatus} icon={<RefreshCw />}>Check status</Action>
        <Action busy={busy === 'usage'} onClick={onRefreshUsage} icon={<RefreshCw />} disabled={!canRefreshUsage}>Refresh usage</Action>
        <Action busy={busy === 'launch'} onClick={onLaunch} icon={<ExternalLink />}>Launch Codex</Action>
        <Action busy={busy === 'default'} onClick={onDefault} icon={<Star />} disabled={profile.isActiveDefault}>Set default</Action>
        <Action busy={busy === 'folder'} onClick={onFolder} icon={<FolderOpen />}>Open folder</Action>
        <Action busy={busy === 'delete'} onClick={onDelete} icon={<Trash2 />} danger>Delete</Action>
      </div>
    </article>
  )
}

function Badge({ tone, children }: { tone: 'active' | 'stale'; children: React.ReactNode }) {
  return (
    <span className={clsx('rounded-full px-2.5 py-1 text-xs font-medium', tone === 'active' ? 'bg-cyan-300/15 text-cyan-100' : 'bg-amber-300/15 text-amber-100')}>
      {children}
    </span>
  )
}

function Metric({ label, value, tone = 'muted' }: { label: string; value: string; tone?: string }) {
  return (
    <div className="rounded-2xl border border-white/8 bg-slate-950/35 p-3">
      <p className="text-xs text-slate-500">{label}</p>
      <p className={clsx('mt-1 truncate text-sm font-semibold', tone === 'good' && 'text-emerald-200', tone === 'bad' && 'text-rose-200', tone === 'muted' && 'text-slate-100')}>
        {value}
      </p>
    </div>
  )
}

function Action({ children, icon, busy, disabled, danger, onClick }: {
  children: React.ReactNode
  icon: React.ReactElement<{ className?: string }>
  busy?: boolean
  disabled?: boolean
  danger?: boolean
  onClick: () => void
}) {
  return (
    <button
      className={clsx('card-action', danger && 'hover:border-rose-300/50 hover:text-rose-100')}
      onClick={onClick}
      disabled={disabled || busy}
    >
      {busy ? <RefreshCw className="h-4 w-4 animate-spin" /> : <span>{icon}</span>}
      {busy ? 'Working...' : children}
    </button>
  )
}
