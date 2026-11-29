import { Outlet } from 'react-router'
import { useLiveUpdates } from '@/app/useLiveUpdates'
import { BuyerSheet } from '@/features/buyers/BuyerSheet'
import { ItemSheet } from '@/features/stock/ItemSheet'
import { Sidebar } from './Sidebar'

/** Linear-style shell: a dark sidebar and the page in an inset panel; buyer and item details open as sheets. */
export function AppShell() {
  const live = useLiveUpdates()
  return (
    <div className="flex h-svh bg-sidebar">
      <Sidebar live={live} />
      <main className="m-2 ml-0 flex min-w-0 flex-1 flex-col overflow-hidden rounded-lg border bg-background">
        <Outlet />
      </main>
      <BuyerSheet />
      <ItemSheet />
    </div>
  )
}
