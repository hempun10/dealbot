import { CameraIcon, HourglassIcon, InboxIcon, MessageCircleIcon, MessagesSquareIcon, MusicIcon, PhoneIcon, SendIcon, SettingsIcon, ShieldCheckIcon, SmartphoneIcon, type LucideIcon } from 'lucide-react'
import { NavLink } from 'react-router'
import type { DashboardState } from '@/api/generated/types.gen'
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip'
import { useDashboardState } from '@/lib/queries'

const NAV: { to: string; label: string; icon: LucideIcon; count: (s: DashboardState) => number; alert?: boolean }[] = [
  { to: '/inbox', label: 'Inbox', icon: InboxIcon, count: (s) => s.escalations.length, alert: true },
  { to: '/conversations', label: 'Conversations', icon: MessagesSquareIcon, count: (s) => s.buyers.length },
  { to: '/stock', label: 'Stock', icon: SmartphoneIcon, count: (s) => s.items.filter((i) => i.status === 'available').length },
  { to: '/waitlist', label: 'Waitlist', icon: HourglassIcon, count: (s) => s.waitlist.length },
]

const CHANNELS: { name: string; icon: LucideIcon; live?: boolean }[] = [
  { name: 'Telegram', icon: SendIcon, live: true },
  { name: 'Instagram', icon: CameraIcon },
  { name: 'WhatsApp', icon: PhoneIcon },
  { name: 'Messenger', icon: MessageCircleIcon },
  { name: 'TikTok', icon: MusicIcon },
]

function NavRow({ to, icon: Icon, label, children }: { to: string; icon: LucideIcon; label: string; children?: React.ReactNode }) {
  return (
    <NavLink
      to={to}
      className="flex h-8 items-center gap-2.5 rounded-md px-2 text-muted-foreground transition-colors duration-120 hover:bg-muted/60 hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:text-foreground max-md:justify-center"
    >
      <Icon className="size-4 shrink-0" aria-hidden />
      <span className="truncate max-md:sr-only">{label}</span>
      {children}
    </NavLink>
  )
}

export function Sidebar({ live }: { live: boolean }) {
  const { data: state } = useDashboardState()

  return (
    <aside className="flex w-60 shrink-0 flex-col gap-5 p-2 max-md:w-14">
      <div className="flex h-10 items-center gap-2 px-2 max-md:justify-center">
        <span className="grid size-6 shrink-0 place-items-center rounded-md bg-brand text-sm" aria-hidden>🤝</span>
        <div className="grid min-w-0 leading-tight max-md:hidden">
          <span className="truncate font-semibold">{state?.shop?.name ?? 'Dealbot'}</span>
          <span className="truncate text-xs text-muted-foreground">Dealbot</span>
        </div>
      </div>

      <nav aria-label="Main" className="grid gap-px">
        {NAV.map((item) => {
          const count = state ? item.count(state) : 0
          return (
            <NavRow key={item.to} to={item.to} icon={item.icon} label={item.label}>
              {count > 0 && (
                <span
                  data-alert={item.alert || undefined}
                  className="ml-auto text-xs text-muted-foreground tabular-nums data-alert:rounded data-alert:bg-brand data-alert:px-1.5 data-alert:text-brand-foreground max-md:hidden"
                >
                  {count}
                </span>
              )}
            </NavRow>
          )
        })}
      </nav>

      <section className="grid gap-px max-md:hidden">
        <h2 className="flex h-7 items-center px-2 text-xs font-medium text-muted-foreground">Channels</h2>
        {CHANNELS.map(({ name, icon: Icon, live: connected }) => (
          <div key={name} data-live={connected || undefined} className="flex h-8 items-center gap-2.5 px-2 text-muted-foreground data-live:text-foreground">
            <Icon className="size-4 shrink-0" aria-hidden />
            <span className="truncate">{name}</span>
            <span className="ml-auto text-xs text-muted-foreground">{connected ? 'Connected' : 'Soon'}</span>
          </div>
        ))}
      </section>

      <div className="mt-auto grid gap-px">
        <NavRow to="/settings" icon={SettingsIcon} label="Settings" />
        <Tooltip>
          <TooltipTrigger render={<div className="flex h-8 items-center gap-2.5 px-2 text-xs text-muted-foreground max-md:justify-center" />}>
            <span data-live={live || undefined} className="grid size-4 place-items-center">
              <span className="size-1.5 rounded-full bg-muted-foreground in-data-live:bg-success" />
            </span>
            <span className="max-md:sr-only">{live ? 'Live' : 'Reconnecting…'}</span>
            <ShieldCheckIcon className="ml-auto size-3.5 max-md:hidden" aria-hidden />
          </TooltipTrigger>
          <TooltipContent side="right">No secrets on this Sprite: Jev, OpenAI, Pinecone and Telegram keys live in Fly connectors.</TooltipContent>
        </Tooltip>
      </div>
    </aside>
  )
}
