import { useState } from 'react'
import { ShieldAlert, X } from 'lucide-react'
import type { Settings } from '../types/settings'

type Props = {
  open: boolean
  settings?: Settings
  onClose: () => void
  onSubmit: (input: Partial<Settings>) => Promise<void>
}

export function SettingsModal({ open, settings, onClose, onSubmit }: Props) {
  const [draft, setDraft] = useState<Settings | undefined>(settings)
  const [saving, setSaving] = useState(false)

  if (!open || !draft) return null

  async function submit(event: React.FormEvent) {
    event.preventDefault()
    if (!draft) return
    setSaving(true)
    try {
      await onSubmit(draft)
      onClose()
    } finally {
      setSaving(false)
    }
  }

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-slate-950/70 p-4 backdrop-blur-md">
      <form className="w-full max-w-2xl rounded-[2rem] border border-white/12 bg-slate-900 p-6 shadow-2xl" onSubmit={submit}>
        <div className="flex items-center justify-between">
          <div>
            <p className="text-xs uppercase tracking-[0.3em] text-cyan-200/70">Settings</p>
            <h2 className="mt-1 text-2xl font-semibold text-white">Local app settings</h2>
          </div>
          <button type="button" className="rounded-full p-2 text-slate-300 hover:bg-white/10" onClick={onClose}>
            <X className="h-5 w-5" />
          </button>
        </div>

        <div className="mt-6 rounded-3xl border border-amber-300/25 bg-amber-300/10 p-4 text-sm text-amber-50">
          <div className="flex gap-3">
            <ShieldAlert className="h-5 w-5 shrink-0" />
            <p>
              `auth.json` contains access tokens and should be treated like a password. This app never displays it and keeps tokens inside each profile codex-home.
            </p>
          </div>
        </div>

        <div className="mt-6 grid gap-5">
          <label className="block">
            <span className="text-sm text-slate-300">Path to Codex binary</span>
            <input
              className="mt-2 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
              value={draft.codexBinaryPath}
              onChange={(event) => setDraft({ ...draft, codexBinaryPath: event.target.value })}
              placeholder="codex"
            />
          </label>

          <div className="grid gap-4 sm:grid-cols-2">
            <label className="block">
              <span className="text-sm text-slate-300">Usage endpoint mode</span>
              <select
                className="mt-2 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
                value={draft.usageEndpointMode}
                onChange={(event) => setDraft({ ...draft, usageEndpointMode: event.target.value as Settings['usageEndpointMode'] })}
              >
                <option value="auto">Auto</option>
                <option value="api-codex-usage">/api/codex/usage only</option>
                <option value="backend-wham-usage">/backend-api/wham/usage only</option>
              </select>
            </label>
            <label className="block">
              <span className="text-sm text-slate-300">Default launch mode</span>
              <select
                className="mt-2 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
                value={draft.defaultLaunchMode}
                onChange={() => setDraft({ ...draft, defaultLaunchMode: 'external-terminal' })}
              >
                <option value="external-terminal">External terminal command</option>
              </select>
            </label>
          </div>

          <label className="flex items-start gap-3 rounded-2xl border border-white/10 bg-white/[0.03] p-4 text-sm text-slate-200">
            <input
              type="checkbox"
              className="mt-1"
              checked={draft.showRawJson}
              onChange={(event) => setDraft({ ...draft, showRawJson: event.target.checked })}
            />
            <span>Show raw usage JSON in profile cards when available. Use only for debugging because the internal response shape may change.</span>
          </label>

          <label className="flex items-start gap-3 rounded-2xl border border-rose-300/20 bg-rose-300/10 p-4 text-sm text-rose-50">
            <input
              type="checkbox"
              className="mt-1"
              checked={draft.syncSelectedProfileToDefaultCodexHome}
              onChange={(event) => setDraft({ ...draft, syncSelectedProfileToDefaultCodexHome: event.target.checked })}
            />
            <span>
              Advanced: Also sync selected profile to default `~/.codex`. Disabled by default. If implemented later, this must back up existing files and require explicit confirmation.
            </span>
          </label>
        </div>

        <div className="mt-6 flex justify-end gap-3">
          <button type="button" className="btn-secondary" onClick={onClose}>Cancel</button>
          <button className="btn-primary" disabled={saving}>{saving ? 'Saving...' : 'Save settings'}</button>
        </div>
      </form>
    </div>
  )
}
