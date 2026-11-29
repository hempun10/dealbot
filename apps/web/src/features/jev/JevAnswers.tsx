import type { JevAnswer } from '@/api/generated/types.gen'
import { Progress } from '@/components/ui/progress'
import { label, percent } from '@/lib/format'
import { scoreText, strength } from './jevLib'

/** Every Jev answer of one decision: choices and scores with their probability bar, yes/no questions as a percentage. */
export function JevAnswers({ answers }: { answers: Record<string, JevAnswer> }) {
  const rows = Object.entries(answers).sort(([, a], [, b]) => Number(a.type === 'noul') - Number(b.type === 'noul'))
  return (
    <dl className="grid gap-x-6 gap-y-2.5 sm:grid-cols-2">
      {rows.map(([name, answer]) => (
        <div key={name} data-question={name} className="grid gap-1 text-xs">
          <div className="flex justify-between gap-2">
            <dt className="text-muted-foreground">{label(name)}</dt>
            <dd className="truncate tabular-nums">
              {answer.type === 'noul'
                ? `yes ${percent(answer.noul)}`
                : answer.type === 'score'
                  ? scoreText(answer)
                  : `${label(answer.choice)} ${percent(strength(answer))}`}
            </dd>
          </div>
          <Progress value={Math.round(strength(answer) * 100)} aria-label={label(name)} />
        </div>
      ))}
    </dl>
  )
}
