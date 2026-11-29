import { useMutation, useQueryClient } from '@tanstack/react-query'
import { CalendarClockIcon, CircleHelpIcon, HandshakeIcon, InboxIcon, PlayIcon, SparklesIcon, UserRoundIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import { toast } from 'sonner'
import { runTickMutation } from '@/api/generated/@tanstack/react-query.gen'
import { EmptyList, PageHeader, RowButton } from '@/components/common/ListPage'
import { Button } from '@/components/ui/button'
import { decisionSummary } from '@/features/jev/jevSummary'
import { label, short } from '@/lib/format'
import { refreshDashboard, useDashboardState, useSheets } from '@/lib/queries'

const KIND_ICON = { question: CircleHelpIcon, handoff: UserRoundIcon, deal: HandshakeIcon } as const

function Section({ title, count, children }: { title: string; count: number; children: ReactNode }) {
  return (
    <section>
      <h2 className="sticky top-0 z-10 flex h-8 items-center gap-1.5 border-b bg-muted/30 px-4 text-xs font-medium text-muted-foreground backdrop-blur">
        {title} <span className="tabular-nums">{count}</span>
      </h2>
      <ul>{children}</ul>
    </section>
  )
}

function Row({ children }: { children: ReactNode }) {
  return <li className="relative flex h-10 items-center gap-3 border-b px-4 transition-colors duration-100 hover:bg-muted/40">{children}</li>
}

/** What needs the seller, what Jev just decided, and what is scheduled. */
export function InboxPage() {
  const { data: state } = useDashboardState()
  const { openBuyer } = useSheets()
  const queryClient = useQueryClient()
  const tick = useMutation({
    ...runTickMutation(),
    onSuccess: (s) => {
      toast.success('Tick done', { description: `${s.holds_prompted} hold prompts · ${s.sent} sent · ${s.skipped} skipped` })
      refreshDashboard(queryClient)
    },
    onError: () => toast.error('Tick failed'),
  })

  const empty = state && !state.escalations.length && !state.decisions.length && !state.followups.length
  return (
    <>
      <PageHeader title="Inbox">
        <Button size="sm" variant="outline" onClick={() => tick.mutate({})} disabled={tick.isPending}>
          <PlayIcon data-icon="inline-start" />
          Run tick
        </Button>
      </PageHeader>
      <div className="flex-1 overflow-y-auto">
        {empty && <EmptyList icon={InboxIcon} title="All quiet" description="Buyer messages, Jev's decisions and questions for you show up here as they happen." />}
        {state && state.escalations.length > 0 && (
          <Section title="Needs you" count={state.escalations.length}>
            {state.escalations.map((e) => {
              const Icon = KIND_ICON[e.kind as keyof typeof KIND_ICON] ?? CircleHelpIcon
              return (
                <Row key={`${e.created_at}-${e.buyer_id}-${e.kind}`}>
                  <Icon className="size-4 shrink-0 text-warning" aria-hidden />
                  <RowButton label={`Open ${e.buyer ?? 'buyer'}`} onClick={() => openBuyer(e.buyer_id)}>
                    <span className="w-28 shrink-0 truncate font-medium">{e.buyer ?? 'Buyer'}</span>
                  </RowButton>
                  <span className="min-w-0 flex-1 truncate text-muted-foreground">{e.question}</span>
                  {e.item && <span className="text-xs text-muted-foreground">#{e.item}</span>}
                  <span className="w-10 text-right text-xs text-muted-foreground tabular-nums">{short(e.created_at)}</span>
                </Row>
              )
            })}
          </Section>
        )}
        {state && state.decisions.length > 0 && (
          <Section title="Latest decisions" count={state.decisions.length}>
            {state.decisions.map((d) => (
              <Row key={d.id}>
                <SparklesIcon className="size-4 shrink-0 text-brand" aria-hidden />
                <RowButton label={`Open ${d.buyer ?? 'buyer'}`} onClick={() => openBuyer(d.buyer_id)}>
                  <span className="w-28 shrink-0 truncate font-medium">{d.buyer ?? 'Buyer'}</span>
                </RowButton>
                <span className="min-w-0 flex-1 truncate text-muted-foreground">{d.message ?? d.reply ?? '—'}</span>
                <span className="max-w-[45%] truncate text-xs max-md:hidden">{decisionSummary(d)}</span>
                {d.item && <span className="text-xs text-muted-foreground">#{d.item}</span>}
                <span className="w-10 text-right text-xs text-muted-foreground tabular-nums">{short(d.created_at)}</span>
              </Row>
            ))}
          </Section>
        )}
        {state && state.followups.length > 0 && (
          <Section title="Scheduled" count={state.followups.length}>
            {state.followups.map((f) => (
              <Row key={`${f.due_at}-${f.buyer_id}-${f.kind}`}>
                <CalendarClockIcon className="size-4 shrink-0 text-muted-foreground" aria-hidden />
                <RowButton label={`Open ${f.buyer ?? 'buyer'}`} onClick={() => openBuyer(f.buyer_id)}>
                  <span className="w-28 shrink-0 truncate font-medium">{f.buyer ?? 'Buyer'}</span>
                </RowButton>
                <span className="min-w-0 flex-1 truncate text-muted-foreground">{label(f.kind)}{f.attempt > 1 && ` (#${f.attempt})`}</span>
                {f.item && <span className="text-xs text-muted-foreground">#{f.item}</span>}
                <span className="text-xs text-muted-foreground">due {new Date(f.due_at * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
              </Row>
            ))}
          </Section>
        )}
      </div>
    </>
  )
}
