import { MessagesSquareIcon, TagIcon } from 'lucide-react'
import { useState } from 'react'
import { EmptyList, FilterButton, PageHeader, RowButton, Toolbar } from '@/components/common/ListPage'
import { Avatar, AvatarFallback } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { initials, label, matches, short } from '@/lib/format'
import { useDashboardState, useSheets } from '@/lib/queries'
import { LabelList } from './labels'
import { PRESET_LABELS } from './presets'

const VIEWS = {
  all: { name: 'All', test: () => true },
  needs: { name: 'Needs you', test: (b: { needs_you: boolean }) => b.needs_you },
  hot: { name: 'Ready to buy', test: (b: { seriousness?: number | null }) => (b.seriousness ?? 0) >= 3 },
  waitlist: { name: 'Waitlist', test: (b: { waitlisted: boolean }) => b.waitlisted },
} as const

type View = keyof typeof VIEWS

/** Every buyer who wrote to the bot, as a dense table; a row opens the conversation sheet. */
export function ConversationsPage() {
  const { data: state } = useDashboardState()
  const { openBuyer } = useSheets()
  const [view, setView] = useState<View>('all')
  const [labelFilter, setLabelFilter] = useState('')
  const [search, setSearch] = useState('')

  const buyers = state?.buyers ?? []
  const allLabels = [...new Set([...PRESET_LABELS, ...buyers.flatMap((b) => b.labels)])]
  const rows = buyers.filter(
    (b) => VIEWS[view].test(b) && (!labelFilter || b.labels.includes(labelFilter)) && matches(search, b.name, b.phone, b.last_message, b.last_item, ...b.labels),
  )

  return (
    <>
      <PageHeader title="Conversations" count={buyers.length} />
      <Toolbar search={search} onSearch={setSearch} placeholder="Search buyers, messages, items">
        {(Object.keys(VIEWS) as View[]).map((key) => (
          <FilterButton key={key} active={view === key} onClick={() => setView(key)} count={buyers.filter(VIEWS[key].test).length}>
            {VIEWS[key].name}
          </FilterButton>
        ))}
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button size="xs" variant={labelFilter ? 'secondary' : 'ghost'} className="text-muted-foreground" />}>
            <TagIcon data-icon="inline-start" />
            {labelFilter || 'Label'}
          </DropdownMenuTrigger>
          <DropdownMenuContent align="start">
            <DropdownMenuRadioGroup value={labelFilter} onValueChange={setLabelFilter}>
              <DropdownMenuRadioItem value="">Any label</DropdownMenuRadioItem>
              {allLabels.map((l) => (
                <DropdownMenuRadioItem key={l} value={l}>{l}</DropdownMenuRadioItem>
              ))}
            </DropdownMenuRadioGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      </Toolbar>

      <div className="flex-1 overflow-auto">
        {state && rows.length === 0 ? (
          <EmptyList icon={MessagesSquareIcon} title={buyers.length ? 'No buyers match' : 'No conversations yet'} description={buyers.length ? 'Try another filter or search.' : 'When someone messages your bot, they appear here.'} />
        ) : (
          <Table>
            <TableHeader className="sticky top-0 z-10 bg-background">
              <TableRow className="text-xs hover:bg-transparent">
                <TableHead className="h-8 pl-4 font-normal text-muted-foreground">Buyer</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground">Labels</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground">Last message</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground max-lg:hidden">Item</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground max-lg:hidden">Stage</TableHead>
                <TableHead className="h-8 font-normal text-muted-foreground max-md:hidden">Intent</TableHead>
                <TableHead className="h-8 pr-4 text-right font-normal text-muted-foreground">Updated</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map((b) => (
                <TableRow key={b.id} className="relative h-10">
                  <TableCell className="min-w-44 pl-4">
                    <RowButton label={`Open ${b.name ?? 'buyer'}`} onClick={() => openBuyer(b.id)}>
                      <span className="flex items-center gap-2">
                        <Avatar size="sm"><AvatarFallback>{initials(b.name)}</AvatarFallback></Avatar>
                        <span className="max-w-36 truncate font-medium">{b.name ?? 'Buyer'}</span>
                        {b.needs_you && <span className="size-1.5 rounded-full bg-warning" title="Needs you" />}
                      </span>
                    </RowButton>
                  </TableCell>
                  <TableCell className="max-w-44"><LabelList labels={b.labels} /></TableCell>
                  <TableCell className="max-w-0 w-full truncate text-muted-foreground">{b.last_message ?? '—'}</TableCell>
                  <TableCell className="text-muted-foreground max-lg:hidden">{b.last_item ? `#${b.last_item}` : '—'}</TableCell>
                  <TableCell className="text-muted-foreground max-lg:hidden">{label(b.last_action)}</TableCell>
                  <TableCell className="max-md:hidden">
                    <span className="flex items-center gap-2 text-xs text-muted-foreground tabular-nums">
                      <span className="h-1 w-12 overflow-hidden rounded-full bg-muted">
                        <span className="block h-full bg-brand" style={{ width: `${((b.seriousness ?? 0) / 4) * 100}%` }} />
                      </span>
                      {b.seriousness != null ? b.seriousness.toFixed(1) : '—'}
                    </span>
                  </TableCell>
                  <TableCell className="pr-4 text-right text-xs text-muted-foreground tabular-nums">{short(b.last_message_at ?? b.created_at)}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </div>
    </>
  )
}
