import { useState } from 'react'
import { X } from 'lucide-react'
import type { Profile, ProfileInput } from '../types/profile'

type Props = {
  profile?: Profile
  open: boolean
  onClose: () => void
  onSubmit: (input: ProfileInput) => Promise<void>
}

export function ProfileFormModal({ profile, open, onClose, onSubmit }: Props) {
  const [input, setInput] = useState<ProfileInput>({
    displayName: profile?.displayName ?? '',
    manualPlanLabel: profile?.manualPlanLabel ?? '',
    manualRenewalDate: profile?.manualRenewalDate ?? '',
    notes: profile?.notes ?? '',
  })
  const [saving, setSaving] = useState(false)

  if (!open) return null

  async function submit(event: React.FormEvent) {
    event.preventDefault()
    setSaving(true)
    try {
      await onSubmit(input)
      onClose()
    } finally {
      setSaving(false)
    }
  }

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-slate-950/70 p-4 backdrop-blur-md">
      <form className="w-full max-w-xl rounded-[2rem] border border-white/12 bg-slate-900 p-6 shadow-2xl" onSubmit={submit}>
        <div className="flex items-center justify-between">
          <div>
            <p className="text-xs uppercase tracking-[0.3em] text-cyan-200/70">Profile</p>
            <h2 className="mt-1 text-2xl font-semibold text-white">{profile ? 'Edit profile' : 'Add profile'}</h2>
          </div>
          <button type="button" className="rounded-full p-2 text-slate-300 hover:bg-white/10" onClick={onClose}>
            <X className="h-5 w-5" />
          </button>
        </div>

        <div className="mt-6 space-y-4">
          <label className="block">
            <span className="text-sm text-slate-300">Display name</span>
            <input
              className="mt-2 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
              value={input.displayName}
              onChange={(event) => setInput({ ...input, displayName: event.target.value })}
              required
              placeholder="Work, Personal, Client A"
            />
          </label>
          <div className="grid gap-4 sm:grid-cols-2">
            <label className="block">
              <span className="text-sm text-slate-300">Manual plan label</span>
              <input
                className="mt-2 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
                value={input.manualPlanLabel ?? ''}
                onChange={(event) => setInput({ ...input, manualPlanLabel: event.target.value })}
                placeholder="Plus, Pro, Team"
              />
            </label>
            <label className="block">
              <span className="text-sm text-slate-300">Renewal date</span>
              <input
                className="mt-2 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
                value={input.manualRenewalDate ?? ''}
                onChange={(event) => setInput({ ...input, manualRenewalDate: event.target.value })}
                type="date"
              />
            </label>
          </div>
          <label className="block">
            <span className="text-sm text-slate-300">Notes</span>
            <textarea
              className="mt-2 min-h-28 w-full rounded-2xl border border-white/10 bg-slate-950/60 px-4 py-3 text-white outline-none focus:border-cyan-300"
              value={input.notes ?? ''}
              onChange={(event) => setInput({ ...input, notes: event.target.value })}
              placeholder="Local notes only. Never paste auth.json or tokens here."
            />
          </label>
        </div>

        <div className="mt-6 flex justify-end gap-3">
          <button type="button" className="btn-secondary" onClick={onClose}>Cancel</button>
          <button className="btn-primary" disabled={saving}>{saving ? 'Saving...' : 'Save profile'}</button>
        </div>
      </form>
    </div>
  )
}
