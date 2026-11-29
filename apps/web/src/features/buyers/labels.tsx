import { cn } from '@/lib/utils'

const DOT: Record<string, string> = {
  prospect: 'bg-chart-1',
  client: 'bg-chart-2',
  vip: 'bg-chart-3',
  'follow up': 'bg-chart-4',
  lowballer: 'bg-chart-5',
}

export function LabelPill({ label, className }: { label: string; className?: string }) {
  return (
    <span className={cn('inline-flex h-5 items-center gap-1.5 rounded-full border px-2 text-xs whitespace-nowrap', className)}>
      <span className={cn('size-1.5 rounded-full bg-muted-foreground', DOT[label])} aria-hidden />
      {label}
    </span>
  )
}

export function LabelList({ labels }: { labels: string[] }) {
  return (
    <span className="flex gap-1 overflow-hidden">
      {labels.map((label) => (
        <LabelPill key={label} label={label} />
      ))}
    </span>
  )
}
