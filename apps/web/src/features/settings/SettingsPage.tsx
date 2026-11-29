import { useForm } from '@tanstack/react-form'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { CameraIcon, KeyRoundIcon, MessageCircleIcon, MusicIcon, PhoneIcon, SendIcon, type LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import { toast } from 'sonner'
import { updateShopMutation } from '@/api/generated/@tanstack/react-query.gen'
import type { Shop } from '@/api/generated/types.gen'
import { FormInput } from '@/components/common/FormFields'
import { PageHeader } from '@/components/common/ListPage'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { FieldGroup } from '@/components/ui/field'
import { shopSchema } from '@/lib/schemas'
import { errorText, refreshDashboard, useDashboardState } from '@/lib/queries'

const CHANNELS: { name: string; icon: LucideIcon; detail: string; live?: boolean }[] = [
  { name: 'Telegram', icon: SendIcon, detail: 'Buyers and your seller chat, through a Sprites connector', live: true },
  { name: 'Instagram', icon: CameraIcon, detail: 'DMs and comments on your posts' },
  { name: 'WhatsApp', icon: PhoneIcon, detail: 'WhatsApp Business messages' },
  { name: 'Messenger', icon: MessageCircleIcon, detail: 'Facebook Page messages' },
  { name: 'TikTok', icon: MusicIcon, detail: 'TikTok Shop and DMs' },
]

function Section({ title, description, children }: { title: string; description: string; children: ReactNode }) {
  return (
    <section className="grid gap-3">
      <div>
        <h2 className="font-medium">{title}</h2>
        <p className="text-muted-foreground">{description}</p>
      </div>
      <div className="rounded-lg border bg-card">{children}</div>
    </section>
  )
}

function ShopForm({ shop }: { shop: Shop }) {
  const queryClient = useQueryClient()
  const save = useMutation({
    ...updateShopMutation(),
    onSuccess: () => {
      toast.success('Settings saved')
      refreshDashboard(queryClient)
    },
    onError: (error) => toast.error(errorText(error, 'Could not save')),
  })
  const form = useForm({
    defaultValues: {
      name: shop.name,
      location: shop.location ?? '',
      payment: shop.payment ?? '',
      warranty: shop.warranty ?? '',
      bargain_pct: String(shop.bargain_pct),
      hold_hours: String(shop.hold_hours),
      quiet_start: shop.quiet_start,
      quiet_end: shop.quiet_end,
    },
    validators: { onChange: shopSchema },
    onSubmit: async ({ value, formApi }) => {
      const text = (v: string) => v.trim() || null
      await save.mutateAsync({
        body: {
          name: value.name.trim(),
          location: text(value.location),
          payment: text(value.payment),
          warranty: text(value.warranty),
          bargain_pct: Number(value.bargain_pct),
          hold_hours: Number(value.hold_hours),
          quiet_start: value.quiet_start,
          quiet_end: value.quiet_end,
        },
      })
      formApi.reset(value)
    },
  })

  return (
    <form
      className="grid gap-8"
      onSubmit={(e) => {
        e.preventDefault()
        void form.handleSubmit()
      }}
    >
      <Section title="Shop" description="What the bot tells buyers about you.">
        <FieldGroup className="gap-4 p-4">
          <form.Field name="name">{(field) => <FormInput field={field} label="Shop name" />}</form.Field>
          <form.Field name="location">{(field) => <FormInput field={field} label="Location" placeholder="New Road, Kathmandu" />}</form.Field>
          <div className="grid gap-4 sm:grid-cols-2">
            <form.Field name="payment">{(field) => <FormInput field={field} label="Payment" placeholder="Cash, eSewa, Khalti" />}</form.Field>
            <form.Field name="warranty">{(field) => <FormInput field={field} label="Warranty" placeholder="7 days checking warranty" />}</form.Field>
          </div>
        </FieldGroup>
      </Section>

      <Section title="Selling rules" description="How the bot bargains and holds phones. Floor prices on items win over the margin.">
        <FieldGroup className="gap-4 p-4">
          <div className="grid gap-4 sm:grid-cols-2">
            <form.Field name="bargain_pct">
              {(field) => <FormInput field={field} label="Bargain margin (%)" inputMode="decimal" description="Most the bot comes down when an item has no floor price." />}
            </form.Field>
            <form.Field name="hold_hours">
              {(field) => <FormInput field={field} label="Hold (hours)" inputMode="numeric" description="How long a ready buyer's phone is kept for them." />}
            </form.Field>
            <form.Field name="quiet_start">{(field) => <FormInput field={field} label="Quiet hours start" type="time" />}</form.Field>
            <form.Field name="quiet_end">
              {(field) => <FormInput field={field} label="Quiet hours end" type="time" description={`No messages the bot starts in between (${shop.timezone}).`} />}
            </form.Field>
          </div>
        </FieldGroup>
      </Section>

      <form.Subscribe selector={(s) => [s.isDirty, s.canSubmit, s.isSubmitting] as const}>
        {([dirty, canSubmit, submitting]) => (
          <Button type="submit" className="justify-self-end" disabled={!dirty || !canSubmit || submitting}>
            Save settings
          </Button>
        )}
      </form.Subscribe>
    </form>
  )
}

export function SettingsPage() {
  const { data: state } = useDashboardState()
  return (
    <>
      <PageHeader title="Settings" />
      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto grid max-w-2xl gap-8 px-4 py-8">
          {state?.shop ? <ShopForm key={JSON.stringify(state.shop)} shop={state.shop} /> : <p className="text-muted-foreground">Run `just sprite-seed` to create the shop profile.</p>}

          <Section title="Channels" description="Where buyers can reach the bot.">
            <ul className="divide-y">
              {CHANNELS.map(({ name, icon: Icon, detail, live }) => (
                <li key={name} className="flex items-center gap-3 px-4 py-3">
                  <span className="grid size-8 place-items-center rounded-md bg-muted"><Icon className="size-4" aria-hidden /></span>
                  <span className="grid min-w-0 flex-1">
                    <span className="font-medium">{name}</span>
                    <span className="truncate text-xs text-muted-foreground">{detail}</span>
                  </span>
                  {live ? <Badge>Connected</Badge> : <Badge variant="outline">Coming soon</Badge>}
                </li>
              ))}
            </ul>
          </Section>

          <Section title="Security" description="How the bot reaches its services.">
            <p className="flex gap-3 p-4 text-muted-foreground">
              <KeyRoundIcon className="mt-0.5 size-4 shrink-0" aria-hidden />
              No API keys live on this Sprite. Jev, OpenAI, Pinecone and Telegram are called through Fly Sprites connectors, which add the keys on the way out.
            </p>
          </Section>
        </div>
      </div>
    </>
  )
}
