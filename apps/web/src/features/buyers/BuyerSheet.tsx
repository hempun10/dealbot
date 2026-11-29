import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { CheckIcon, PlusIcon, TagIcon } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { toast } from 'sonner'
import { getConversationOptions, updateBuyerMutation } from '@/api/generated/@tanstack/react-query.gen'
import type { Buyer, DashboardState, Decision } from '@/api/generated/types.gen'
import { Avatar, AvatarFallback } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Input } from '@/components/ui/input'
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { JevLine } from '@/features/jev/JevLine'
import { errorText, refreshDashboard, useDashboardState, useSheets } from '@/lib/queries'
import { initials, label, relative, rupees } from '@/lib/format'
import { LabelPill } from './labels'
import { PRESET_LABELS } from './presets'

function Property({ name, children }: { name: string; children: ReactNode }) {
  return (
    <>
      <dt className="py-1 text-muted-foreground">{name}</dt>
      <dd className="min-w-0 py-1">{children}</dd>
    </>
  )
}

function Labels({ buyer, onSave }: { buyer: Buyer; onSave: (labels: string[]) => void }) {
  const [draft, setDraft] = useState('')
  const options = [...new Set([...PRESET_LABELS, ...buyer.labels])]
  const toggle = (l: string) => onSave(buyer.labels.includes(l) ? buyer.labels.filter((x) => x !== l) : [...buyer.labels, l])
  const add = () => {
    const l = draft.trim().toLowerCase()
    if (l && !buyer.labels.includes(l)) onSave([...buyer.labels, l])
    setDraft('')
  }
  return (
    <div className="flex flex-wrap items-center gap-1">
      {buyer.labels.map((l) => (
        <button key={l} type="button" onClick={() => toggle(l)} aria-label={`Remove label ${l}`} className="rounded-full hover:opacity-70">
          <LabelPill label={l} />
        </button>
      ))}
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button size="xs" variant="ghost" className="text-muted-foreground" />}>
          <TagIcon data-icon="inline-start" />
          {buyer.labels.length ? 'Edit' : 'Add label'}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          {options.map((l) => (
            <DropdownMenuCheckboxItem key={l} checked={buyer.labels.includes(l)} onCheckedChange={() => toggle(l)}>
              <LabelPill label={l} className="border-0 px-0" />
            </DropdownMenuCheckboxItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
      <form onSubmit={(e) => { e.preventDefault(); add() }} className="flex items-center">
        <Input value={draft} onChange={(e) => setDraft(e.target.value)} placeholder="New label" aria-label="New label" maxLength={24} className="h-6 w-24 text-xs" />
        {draft.trim() && (
          <Button type="submit" size="icon-xs" variant="ghost" aria-label="Add label"><PlusIcon /></Button>
        )}
      </form>
    </div>
  )
}

function Notes({ buyer, onSave, saving }: { buyer: Buyer; onSave: (notes: string) => void; saving: boolean }) {
  const [notes, setNotes] = useState(buyer.notes ?? '')
  const dirty = notes !== (buyer.notes ?? '')
  return (
    <div className="grid gap-2">
      <Textarea value={notes} onChange={(e) => setNotes(e.target.value)} placeholder="Private notes: what they want, when they come, anything to remember" aria-label="Notes" className="min-h-16 text-sm" />
      {dirty && (
        <Button size="sm" className="justify-self-end" disabled={saving} onClick={() => onSave(notes)}>
          <CheckIcon data-icon="inline-start" />
          Save notes
        </Button>
      )}
    </div>
  )
}

function Bubble({ from, children }: { from: 'in' | 'out'; children: string }) {
  return (
    <p
      data-from={from}
      className="w-fit max-w-[85%] rounded-2xl rounded-bl-md bg-muted px-3 py-2 text-sm whitespace-pre-wrap data-[from=out]:ml-auto data-[from=out]:rounded-br-md data-[from=out]:rounded-bl-2xl data-[from=out]:bg-brand data-[from=out]:text-brand-foreground"
    >
      {children}
    </p>
  )
}

function Thread({ buyerId }: { buyerId: number }) {
  const { data, isPending } = useQuery(getConversationOptions({ path: { id: buyerId } }))
  if (isPending) {
    return (
      <div className="grid gap-3 p-4">
        <Skeleton className="h-9 w-2/3" />
        <Skeleton className="ml-auto h-9 w-1/2" />
      </div>
    )
  }
  if (!data?.messages.length) return <p className="p-4 text-muted-foreground">No messages yet.</p>
  const byMessage = new Map<number, Decision>(data.decisions.filter((d) => d.message_id != null).map((d) => [d.message_id!, d]))
  return (
    <ol className="grid gap-2.5 p-4">
      {data.messages.map((m) => {
        const decision = byMessage.get(m.id)
        return (
          <li key={m.id} className="grid gap-2">
            {m.direction === 'in' && <span className="text-xs text-muted-foreground">{relative(m.created_at)}{m.item && ` · #${m.item}`}</span>}
            <Bubble from={m.direction === 'in' ? 'in' : 'out'}>{m.text}</Bubble>
            {decision && <div className="py-1"><JevLine decision={decision} /></div>}
          </li>
        )
      })}
    </ol>
  )
}

function BuyerDetail({ buyer, state }: { buyer: Buyer; state: DashboardState }) {
  const queryClient = useQueryClient()
  const save = useMutation({
    ...updateBuyerMutation(),
    onSuccess: () => refreshDashboard(queryClient),
    onError: (error) => toast.error(errorText(error, 'Could not save')),
  })
  const update = (labels: string[], notes = buyer.notes ?? null) => save.mutate({ path: { id: buyer.id }, body: { labels, notes } })
  const wants = state.waitlist.find((w) => w.buyer_id === buyer.id)
  const held = state.items.find((i) => i.reserved_by_id === buyer.id && i.status === 'reserved')

  return (
    <>
      <SheetHeader className="border-b">
        <div className="flex items-center gap-3">
          <Avatar><AvatarFallback>{initials(buyer.name)}</AvatarFallback></Avatar>
          <div className="grid">
            <SheetTitle>{buyer.name ?? 'Buyer'}</SheetTitle>
            <SheetDescription>
              {label(buyer.channel)}{buyer.phone && ` · ${buyer.phone}`} · first message {relative(buyer.created_at)}
            </SheetDescription>
          </div>
        </div>
      </SheetHeader>
      <div className="flex-1 overflow-y-auto">
        <dl className="grid grid-cols-[6.5rem_1fr] items-start gap-x-3 border-b p-4 text-sm">
          <Property name="Labels"><Labels buyer={buyer} onSave={(labels) => update(labels)} /></Property>
          <Property name="Buyer type">{label(buyer.type)}</Property>
          <Property name="Intent">{buyer.seriousness != null ? `${buyer.seriousness.toFixed(1)} / 4` : '—'}</Property>
          {held && <Property name="Holding">{held.model} #{held.code} · ends {relative(held.hold_until)}</Property>}
          {wants && <Property name="Waitlist">{wants.wants}{wants.max_budget != null && ` · up to ${rupees(wants.max_budget)}`}</Property>}
          <Property name="Notes"><Notes key={buyer.notes ?? ''} buyer={buyer} saving={save.isPending} onSave={(notes) => update(buyer.labels, notes)} /></Property>
        </dl>
        <h3 className="px-4 pt-4 text-xs font-medium text-muted-foreground">Conversation</h3>
        <Thread buyerId={buyer.id} />
      </div>
    </>
  )
}

/** The buyer behind `?buyer=<id>`: properties, labels, notes and the whole conversation with Jev's readings. */
export function BuyerSheet() {
  const { buyerId, close } = useSheets()
  const { data: state } = useDashboardState()
  const [shown, setShown] = useState(buyerId)
  if (buyerId != null && buyerId !== shown) setShown(buyerId)
  const buyer = state?.buyers.find((b) => b.id === shown)

  return (
    <Sheet open={buyerId != null} onOpenChange={(open) => !open && close()} onOpenChangeComplete={(open) => !open && setShown(null)}>
      <SheetContent className="w-full gap-0 sm:max-w-xl">
        {buyer && state ? <BuyerDetail key={buyer.id} buyer={buyer} state={state} /> : <SheetHeader><SheetTitle>Buyer</SheetTitle></SheetHeader>}
      </SheetContent>
    </Sheet>
  )
}
