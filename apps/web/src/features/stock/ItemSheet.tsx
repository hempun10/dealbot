import { useForm } from '@tanstack/react-form'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { TimerOffIcon } from 'lucide-react'
import { useState } from 'react'
import { toast } from 'sonner'
import { expireHoldMutation, updateItemMutation } from '@/api/generated/@tanstack/react-query.gen'
import type { Item } from '@/api/generated/types.gen'
import { FormInput, FormTextarea } from '@/components/common/FormFields'
import { Button } from '@/components/ui/button'
import { FieldGroup } from '@/components/ui/field'
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet'
import { isPast, relative } from '@/lib/format'
import { itemSchema } from '@/lib/schemas'
import { errorText, refreshDashboard, useDashboardState, useSheets } from '@/lib/queries'
import { ItemPhoto } from './ItemPhoto'
import { StatusBadge } from './StatusBadge'

function ItemForm({ item }: { item: Item }) {
  const queryClient = useQueryClient()
  const save = useMutation({
    ...updateItemMutation(),
    onSuccess: () => {
      toast.success(`#${item.code} saved`)
      refreshDashboard(queryClient)
    },
    onError: (error) => toast.error(errorText(error, 'Could not save')),
  })
  const form = useForm({
    defaultValues: {
      model: item.model,
      brand: item.brand ?? '',
      storage: item.storage ?? '',
      battery: item.battery ?? '',
      condition: item.condition ?? '',
      defects: item.defects.join(', '),
      caption: item.caption ?? '',
      price: String(item.price),
      floor_price: item.floor_price == null ? '' : String(item.floor_price),
    },
    validators: { onChange: itemSchema },
    onSubmit: async ({ value, formApi }) => {
      const text = (v: string) => v.trim() || null
      await save.mutateAsync({
        path: { code: item.code },
        body: {
          model: value.model.trim(),
          brand: text(value.brand),
          storage: text(value.storage),
          battery: text(value.battery),
          condition: text(value.condition),
          defects: value.defects.split(',').map((d) => d.trim()).filter(Boolean),
          caption: text(value.caption),
          price: Number(value.price),
          floor_price: value.floor_price.trim() ? Number(value.floor_price) : null,
        },
      })
      formApi.reset(value)
    },
  })

  return (
    <form
      className="flex min-h-0 flex-1 flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        void form.handleSubmit()
      }}
    >
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        <FieldGroup className="gap-4">
          <form.Field name="model">{(field) => <FormInput field={field} label="Model" />}</form.Field>
          <div className="grid grid-cols-2 gap-4">
            <form.Field name="brand">{(field) => <FormInput field={field} label="Brand" />}</form.Field>
            <form.Field name="storage">{(field) => <FormInput field={field} label="Storage" placeholder="128GB" />}</form.Field>
            <form.Field name="battery">{(field) => <FormInput field={field} label="Battery health" placeholder="87%" />}</form.Field>
            <form.Field name="condition">{(field) => <FormInput field={field} label="Condition" placeholder="Like new" />}</form.Field>
            <form.Field name="price">{(field) => <FormInput field={field} label="Price (Rs)" inputMode="numeric" />}</form.Field>
            <form.Field name="floor_price">
              {(field) => <FormInput field={field} label="Floor price (Rs)" inputMode="numeric" description="Lowest you accept. Never shown to buyers." />}
            </form.Field>
          </div>
          <form.Field name="defects">{(field) => <FormInput field={field} label="Defects" placeholder="small scratch, back glass crack" description="Comma separated. The bot mentions them honestly." />}</form.Field>
          <form.Field name="caption">{(field) => <FormTextarea field={field} label="Description" rows={4} description="The post caption buyers see." />}</form.Field>
        </FieldGroup>
      </div>
      <SheetFooter className="flex-row items-center border-t">
        <span className="text-xs text-muted-foreground">Post, sold and release stay in your Telegram chat.</span>
        <form.Subscribe selector={(s) => [s.isDirty, s.canSubmit, s.isSubmitting] as const}>
          {([dirty, canSubmit, submitting]) => (
            <Button type="submit" className="ml-auto" disabled={!dirty || !canSubmit || submitting}>
              Save changes
            </Button>
          )}
        </form.Subscribe>
      </SheetFooter>
    </form>
  )
}

function ItemDetail({ item }: { item: Item }) {
  const queryClient = useQueryClient()
  const { openBuyer } = useSheets()
  const expire = useMutation({
    ...expireHoldMutation(),
    onSuccess: () => {
      toast.success(`Hold on #${item.code} ended`, { description: 'You were asked in Telegram whether the buyer came.' })
      refreshDashboard(queryClient)
    },
    onError: () => toast.error('Could not end the hold'),
  })

  return (
    <>
      <SheetHeader>
        <div className="flex items-center gap-2">
          <SheetTitle>{item.model}</SheetTitle>
          <span className="text-muted-foreground">#{item.code}</span>
          <StatusBadge status={item.status} />
        </div>
        <SheetDescription>
          Listed {relative(item.created_at)} · {item.interested} interested
        </SheetDescription>
      </SheetHeader>
      <div className="grid gap-3 px-4 pb-4">
        {item.photo_count > 0 && (
          <div className="flex gap-2">
            {Array.from({ length: Math.min(item.photo_count, 4) }, (_, index) => (
              <ItemPhoto key={index} code={item.code} index={index} className="size-24" />
            ))}
          </div>
        )}
        {item.status === 'reserved' && (
          <div className="flex items-center gap-2 rounded-lg border bg-muted/30 px-3 py-2 text-sm">
            <span className="min-w-0 flex-1">
              Held for{' '}
              {item.reserved_by_id != null ? (
                <button type="button" className="font-medium hover:underline" onClick={() => openBuyer(item.reserved_by_id!)}>
                  {item.reserved_by ?? 'a buyer'}
                </button>
              ) : (
                'a buyer'
              )}{' '}
              · {item.hold_prompted ? 'you were asked' : `${isPast(item.hold_until) ? 'ended' : 'ends'} ${relative(item.hold_until)}`}
            </span>
            {!item.hold_prompted && (
              <Button size="sm" variant="outline" disabled={expire.isPending} onClick={() => expire.mutate({ path: { code: item.code } })}>
                <TimerOffIcon data-icon="inline-start" />
                Expire hold
              </Button>
            )}
          </div>
        )}
      </div>
      <ItemForm item={item} />
    </>
  )
}

/** The item behind `?item=<code>`: photos, hold and an edit form for its facts and prices. */
export function ItemSheet() {
  const { itemCode, close } = useSheets()
  const { data: state } = useDashboardState()
  const [shown, setShown] = useState(itemCode)
  if (itemCode != null && itemCode !== shown) setShown(itemCode)
  const item = state?.items.find((i) => i.code === shown)

  return (
    <Sheet open={itemCode != null} onOpenChange={(open) => !open && close()} onOpenChangeComplete={(open) => !open && setShown(null)}>
      <SheetContent className="w-full gap-0 sm:max-w-lg">
        {item ? <ItemDetail key={item.code} item={item} /> : <SheetHeader><SheetTitle>Item</SheetTitle></SheetHeader>}
      </SheetContent>
    </Sheet>
  )
}
