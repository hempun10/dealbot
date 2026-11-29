import { ChevronDownIcon, SparklesIcon } from 'lucide-react'
import type { Decision } from '@/api/generated/types.gen'
import { Button } from '@/components/ui/button'
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible'
import { label, percent, rupees } from '@/lib/format'
import { highlights, strength } from './jevLib'
import { JevAnswers } from './JevAnswers'

/** What Jev read in the buyer's message and what the shop did about it; the full answers open below. */
export function JevLine({ decision }: { decision: Decision }) {
  const answers = decision.answers
  const next = answers?.next_action

  return (
    <Collapsible className="grid gap-2 text-xs">
      <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
        <SparklesIcon className="size-3.5 text-brand" aria-hidden />
        {next?.choice && (
          <span className="text-muted-foreground">
            Jev: {label(next.choice)} <span className="tabular-nums">{percent(strength(next))}</span> →
          </span>
        )}
        <span className="font-medium">{label(decision.action)}</span>
        {decision.price_quoted != null && <span className="font-medium tabular-nums">{rupees(decision.price_quoted)}</span>}
        {answers && (
          <CollapsibleTrigger render={<Button variant="ghost" size="xs" className="ml-auto text-muted-foreground" />}>
            All answers
            <ChevronDownIcon data-icon="inline-end" className="transition-transform duration-150 in-data-panel-open:rotate-180" />
          </CollapsibleTrigger>
        )}
      </div>
      {answers && (
        <div className="flex flex-wrap gap-1 pl-5.5">
          {highlights(answers).map((h) => (
            <span
              key={h.key}
              data-yes={h.yes || undefined}
              className="rounded-md bg-muted px-1.5 py-0.5 text-muted-foreground tabular-nums data-yes:bg-warning/15 data-yes:text-foreground"
            >
              {h.text}
            </span>
          ))}
        </div>
      )}
      {answers && (
        <CollapsibleContent className="ml-5.5 rounded-lg border p-3">
          <JevAnswers answers={answers} />
        </CollapsibleContent>
      )}
    </Collapsible>
  )
}
