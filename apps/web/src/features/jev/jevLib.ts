import type { JevAnswer } from '@/api/generated/types.gen'
import { label, percent } from '@/lib/format'

/** Probability of the answer Jev gave, as 0 to 1. Scores run from 0 to the last criterion. */
export function strength(answer: JevAnswer): number {
  if (answer.type === 'noul') return answer.noul ?? 0
  if (answer.type === 'score') return (answer.score ?? 0) / scoreTop(answer)
  return answer.choice ? (answer.probabilities?.[answer.choice] ?? answer.confidence ?? 0) : 0
}

function scoreTop(answer: JevAnswer): number {
  return Math.max(1, Object.keys(answer.legend ?? {}).length - 1)
}

/** "3.7 / 4" */
export function scoreText(answer: JevAnswer): string {
  return `${(answer.score ?? 0).toFixed(1)} / ${scoreTop(answer)}`
}

/** The few answers worth reading at a glance: who the buyer is, how ready, how they feel, and every yes. */
export function highlights(answers: Record<string, JevAnswer>): { key: string; text: string; yes?: boolean }[] {
  const out: { key: string; text: string; yes?: boolean }[] = []
  const { buyer_type: type, intent, buyer_mood: mood } = answers
  if (type?.choice) out.push({ key: 'buyer_type', text: `${label(type.choice)} ${percent(strength(type))}` })
  if (intent?.score != null) out.push({ key: 'intent', text: `intent ${scoreText(intent)}` })
  if (mood?.choice) out.push({ key: 'buyer_mood', text: label(mood.choice) })
  for (const [key, answer] of Object.entries(answers)) {
    if (answer.type === 'noul' && (answer.noul ?? 0) >= 0.5) out.push({ key, text: `${label(key)} ${percent(answer.noul)}`, yes: true })
  }
  return out
}
