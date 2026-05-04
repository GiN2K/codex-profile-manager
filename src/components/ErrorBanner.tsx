import { AlertTriangle, X } from 'lucide-react'

type Props = {
  title?: string
  message: string
  details?: string
  onDismiss?: () => void
}

export function ErrorBanner({ title = 'Something needs attention', message, details, onDismiss }: Props) {
  return (
    <div className="rounded-3xl border border-rose-400/40 bg-rose-500/10 p-4 text-rose-100 shadow-soft">
      <div className="flex items-start gap-3">
        <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0" />
        <div className="min-w-0 flex-1">
          <p className="font-semibold">{title}</p>
          <p className="mt-1 text-sm text-rose-100/85">{message}</p>
          {details ? (
            <details className="mt-2 text-xs text-rose-100/75">
              <summary className="cursor-pointer">Developer details</summary>
              <pre className="mt-2 whitespace-pre-wrap rounded-2xl bg-black/25 p-3">{details}</pre>
            </details>
          ) : null}
        </div>
        {onDismiss ? (
          <button className="rounded-full p-1 text-rose-100/80 hover:bg-white/10" onClick={onDismiss} aria-label="Dismiss">
            <X className="h-4 w-4" />
          </button>
        ) : null}
      </div>
    </div>
  )
}
