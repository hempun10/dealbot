import { SmartphoneIcon } from 'lucide-react'
import { useState } from 'react'
import { EmptyList, FilterButton, PageHeader, RowButton, Toolbar } from '@/components/common/ListPage'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { matches, rupees, short } from '@/lib/format'
import { useDashboardState, useSheets } from '@/lib/queries'
import { ItemPhoto } from './ItemPhoto'
import { StatusBadge } from './StatusBadge'

const STATUSES = ['all', 'available', 'reserved', 'sold', 'draft'] as const
type Status = (typeof STATUSES)[number]

/** Every listed phone; a row opens the item sheet to edit it. */
export function StockPage() {
  const { data: state } = useDashboardState()
  const { openItem } = useSheets()
  const [status, setStatus] = useState<Status>('all')
  const [search, setSearch] = useState('')

  const items = state?.items ?? []
  const count = (s: Status) => (s === 'all' ? items.length : items.filter((i) => i.status === s).length)
  const rows = items.filter(
    (i) => (status === 'all' || i.status === status) && matches(search, i.code, i.model, i.brand, i.storage, i.condition, i.reserved_by),
  )

  return (
    <>
      <PageHeader title="Stock" count={items.length}>
        <span className="text-xs text-muted-foreground max-sm:hidden">New phones: send the bot a photo and one line</span>
      </PageHeader>
      <Toolbar search={search} onSearch={setSearch} placeholder="Search model, code, buyer">
        {STATUSES.map((s) => (
          <FilterButton key={s} active={status === s} onClick={() => setStatus(s)} count={count(s)}>
            {s === 'all' ? 'All' : s[0].toUpperCase() + s.slice(1)}
          </FilterButton>
        ))}
      </Toolbar>

      <div className="flex-1 overflow-auto">
        {state && rows.length === 0 ? (
          <EmptyList icon={SmartphoneIcon} title={items.length ? 'No phones match' : 'No stock yet'} description={items.length ? 'Try another filter or search.' : 'Send the bot a photo of a phone with one line (model, storage, price) to list it.'} />
        ) : (
          <Table>
            <TableHeader className="sticky top-0 z-10 bg-background">
              <TableRow className="text-xs hover:bg-transparent">
                <TableHead className="h-8 pl-4 font-normal text-muted-foreground">Phone</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground max-md:hidden">Details</TableHead>
                <TableHead className="h-8 text-right font-normal text-muted-foreground">Price</TableHead>
                <TableHead className="h-8 text-right font-normal text-muted-foreground max-sm:hidden">Floor</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground">Status</TableHead>
                <TableHead className="h-8 text-right font-normal text-muted-foreground max-lg:hidden">Interested</TableHead>
                <TableHead className="h-8 pr-4 text-right font-normal text-muted-foreground">Listed</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map((i) => (
                <TableRow key={i.code} data-status={i.status} className="relative h-11 data-[status=sold]:text-muted-foreground">
                  <TableCell className="min-w-56 pl-4">
                    <RowButton label={`Open ${i.model} ${i.code}`} onClick={() => openItem(i.code)}>
                      <span className="flex items-center gap-2.5">
                        {i.photo_count > 0 ? <ItemPhoto code={i.code} className="size-7" /> : <span className="grid size-7 place-items-center rounded-md bg-muted"><SmartphoneIcon className="size-3.5 text-muted-foreground" aria-hidden /></span>}
                        <span className="grid leading-tight">
                          <span className="max-w-48 truncate font-medium">{i.model}</span>
                          <span className="text-xs text-muted-foreground">#{i.code}</span>
                        </span>
                      </span>
                    </RowButton>
                  </TableCell>
                  <TableCell className="max-w-0 w-full truncate text-muted-foreground max-md:hidden">
                    {[i.storage, i.battery && `battery ${i.battery}`, i.condition].filter(Boolean).join(' · ') || '—'}
                  </TableCell>
                  <TableCell className="text-right tabular-nums">{rupees(i.price)}</TableCell>
                  <TableCell className="text-right text-muted-foreground tabular-nums max-sm:hidden">{rupees(i.floor_price)}</TableCell>
                  <TableCell>
                    <span className="flex items-center gap-2">
                      <StatusBadge status={i.status} />
                      {i.status === 'reserved' && i.reserved_by && <span className="max-w-24 truncate text-xs text-muted-foreground">{i.reserved_by}</span>}
                    </span>
                  </TableCell>
                  <TableCell className="text-right text-muted-foreground tabular-nums max-lg:hidden">{i.interested || '—'}</TableCell>
                  <TableCell className="pr-4 text-right text-xs text-muted-foreground tabular-nums">{short(i.created_at)}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </div>
    </>
  )
}
