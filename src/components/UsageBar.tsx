import clsx from 'clsx'
import type { UsageWindow } from '../types/profile'
import { formatReset, usageText } from '../services/formatters'

type Props = {
  title: string
  window?: UsageWindow
}

export function UsageBar({ title, window }: Props) {
  const used = window?.usedPercent ?? 0
  const tone = used >= 85 ? 'from-rose-400 to-red-500' : used >= 60 ? 'from-amber-300 to-orange-500' : 'from-emerald-300 to-teal-400'

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-3">
        <span className="text-sm font-medium text-slate-100">{title}</span>
        <span className="rounded-full bg-white/8 px-2 py-1 text-xs text-slate-300">{window?.label ?? 'Not available'}</span>
      </div>
      <div className="h-3 overflow-hidden rounded-full bg-slate-950/60 ring-1 ring-white/10">
        <div
          className={clsx('h-full rounded-full bg-gradient-to-r transition-all duration-500', tone)}
          style={{ width: `${Math.max(0, Math.min(100, used))}%` }}
        />
      </div>
      <div className="flex items-center justify-between gap-3 text-xs text-slate-400">
        <span>{usageText(window)}</span>
        <span>{formatReset(window)}</span>
      </div>
    </div>
  )
}
