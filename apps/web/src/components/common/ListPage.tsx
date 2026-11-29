import { SearchIcon, type LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty'
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group'

/** The 48px title row of a page. */
export function PageHeader({ title, count, children }: { title: string; count?: number; children?: ReactNode }) {
  return (
    <header className="flex h-12 shrink-0 items-center gap-2 border-b px-4">
      <h1 className="font-medium">{title}</h1>
      {count != null && <span className="text-muted-foreground tabular-nums">{count}</span>}
      <div className="ml-auto flex items-center gap-2">{children}</div>
    </header>
  )
}

/** Filter buttons and the search box under the page title. */
export function Toolbar({ children, search, onSearch, placeholder = 'Search' }: {
  children?: ReactNode
  search: string
  onSearch: (value: string) => void
  placeholder?: string
}) {
  return (
    <div className="flex min-h-11 shrink-0 flex-wrap items-center gap-1 border-b px-4 py-1.5">
      {children}
      <InputGroup className="ml-auto h-7 w-56 max-sm:w-full">
        <InputGroupAddon>
          <SearchIcon aria-hidden />
        </InputGroupAddon>
        <InputGroupInput aria-label={placeholder} placeholder={placeholder} value={search} onChange={(e) => onSearch(e.target.value)} />
      </InputGroup>
    </div>
  )
}

/** One filter in the toolbar ("All 12", "Reserved 2"). */
export function FilterButton({ active, onClick, children, count }: { active: boolean; onClick: () => void; children: ReactNode; count?: number }) {
  return (
    <Button size="xs" variant={active ? 'secondary' : 'ghost'} aria-pressed={active} onClick={onClick} className="text-muted-foreground aria-pressed:text-foreground">
      {children}
      {count != null && <span className="text-muted-foreground tabular-nums">{count}</span>}
    </Button>
  )
}

/** A whole table row opens the sheet: the first cell's button stretches over the row (keyboard and screen readers get a real button). */
export function RowButton({ onClick, children, label }: { onClick: () => void; children: ReactNode; label: string }) {
  return (
    <button type="button" aria-label={label} onClick={onClick} className="text-left outline-none after:absolute after:inset-0 after:content-[''] focus-visible:after:ring-2 focus-visible:after:ring-ring/50 focus-visible:after:ring-inset">
      {children}
    </button>
  )
}

export function EmptyList({ icon: Icon, title, description }: { icon: LucideIcon; title: string; description: string }) {
  return (
    <Empty className="min-h-80">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Icon />
        </EmptyMedia>
        <EmptyTitle>{title}</EmptyTitle>
        <EmptyDescription>{description}</EmptyDescription>
      </EmptyHeader>
    </Empty>
  )
}
