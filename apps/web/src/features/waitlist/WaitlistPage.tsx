import { HourglassIcon } from 'lucide-react'
import { useState } from 'react'
import { EmptyList, PageHeader, RowButton, Toolbar } from '@/components/common/ListPage'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { matches, percent, rupees, short } from '@/lib/format'
import { useDashboardState, useSheets } from '@/lib/queries'

/** Buyers waiting for a phone, with the best match Pinecone found and Jev's confirmation. */
export function WaitlistPage() {
  const { data: state } = useDashboardState()
  const { openBuyer } = useSheets()
  const [search, setSearch] = useState('')
  const entries = state?.waitlist ?? []
  const rows = entries.filter((w) => matches(search, w.buyer, w.wants))
  const bestMatch = (buyerId: number) =>
    state?.matches.filter((m) => m.buyer_id === buyerId).sort((a, b) => (b.jev_yes ?? 0) - (a.jev_yes ?? 0))[0]

  return (
    <>
      <PageHeader title="Waitlist" count={entries.length} />
      <Toolbar search={search} onSearch={setSearch} placeholder="Search buyers, wants">
        <span className="text-xs text-muted-foreground">Pinecone finds similar phones when you post one; Jev confirms each match before the bot writes.</span>
      </Toolbar>
      <div className="flex-1 overflow-auto">
        {state && rows.length === 0 ? (
          <EmptyList icon={HourglassIcon} title="Nobody is waiting" description="When a buyer asks for a phone you do not have, the bot offers to tell them when one arrives." />
        ) : (
          <Table>
            <TableHeader className="sticky top-0 z-10 bg-background">
              <TableRow className="text-xs hover:bg-transparent">
                <TableHead className="h-8 pl-4 font-normal text-muted-foreground">Buyer</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground">Wants</TableHead>
                <TableHead className="h-8 text-right font-normal text-muted-foreground">Budget</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground max-md:hidden">Best match</TableHead>
                <TableHead className="h-8 pr-4 text-right font-normal text-muted-foreground">Added</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map((w) => {
                const match = bestMatch(w.buyer_id)
                return (
                  <TableRow key={`${w.buyer_id}-${w.created_at}`} className="relative h-10">
                    <TableCell className="pl-4">
                      <RowButton label={`Open ${w.buyer ?? 'buyer'}`} onClick={() => openBuyer(w.buyer_id)}>
                        <span className="font-medium">{w.buyer ?? 'Buyer'}</span>
                      </RowButton>
                    </TableCell>
                    <TableCell className="max-w-0 w-full truncate">{w.wants}</TableCell>
                    <TableCell className="text-right text-muted-foreground tabular-nums">{w.max_budget != null ? rupees(w.max_budget) : '—'}</TableCell>
                    <TableCell className="text-muted-foreground max-md:hidden">
                      {match ? (
                        <span className="tabular-nums">
                          {match.model} · {percent(match.score)} similar · Jev {percent(match.jev_yes)}
                          {match.notified_at != null && <span className="text-foreground"> · messaged</span>}
                        </span>
                      ) : (
                        '—'
                      )}
                    </TableCell>
                    <TableCell className="pr-4 text-right text-xs text-muted-foreground tabular-nums">{short(w.created_at)}</TableCell>
                  </TableRow>
                )
              })}
            </TableBody>
          </Table>
        )}
      </div>
    </>
  )
}
