import { Badge } from '@/components/ui/badge'
import { cn } from '@/lib/utils'

const dot: Record<string, string> = {
  available: 'bg-success',
  reserved: 'bg-warning',
  sold: 'bg-muted-foreground',
  draft: 'bg-transparent ring-1 ring-muted-foreground',
}

export function StatusBadge({ status }: { status: string }) {
  return (
    <Badge variant="outline" data-status={status}>
      <span data-icon="inline-start" className={cn('size-1.5 rounded-full', dot[status])} />
      {status}
    </Badge>
  )
}
