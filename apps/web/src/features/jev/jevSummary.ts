import type { Decision } from '@/api/generated/types.gen'
import { label, percent, rupees } from '@/lib/format'
import { strength } from './jevLib'

/** "negotiate 88% → counter offer · Rs 49,500" for one-line list rows. */
export function decisionSummary(decision: Decision): string {
  const next = decision.answers?.next_action
  const jev = next?.choice ? `${label(next.choice)} ${percent(strength(next))} → ` : ''
  const price = decision.price_quoted != null ? ` · ${rupees(decision.price_quoted)}` : ''
  return `${jev}${label(decision.action)}${price}`
}
