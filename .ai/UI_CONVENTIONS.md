# UI conventions (dashboard)

Adapted from [coollabsio/orbit](https://github.com/coollabsio/orbit).

## Look

Linear-style: a dark sidebar and the page in an inset rounded panel (`app/shell/AppShell.tsx`).

- **Sidebar** (`app/shell/Sidebar.tsx`): shop name, pages with counts (Inbox badge = open escalations), channels
  (Telegram connected, others "Soon"), Settings. It collapses to icons below `md`.
- **Pages** start with a 48px `PageHeader` and an optional `Toolbar` (filter buttons + search), both in
  `components/common/ListPage.tsx`. Lists are dense shadcn tables with a sticky header; the first cell holds a
  `RowButton` stretched over the row, so the whole row is one button.
- **Detail lives in a right-side Sheet**, opened from the URL (`?buyer=<id>`, `?item=<code>`, `useSheets()` in
  `lib/queries.ts`), so a link opens the same view and Back closes it. The buyer sheet shows labels, notes and the
  thread with a Jev line under each decided message; the item sheet shows photos, the hold and the edit form.
- Filtering and search run in the browser over the state (server caps lists at 500 rows).
- Labels: presets in `features/buyers/presets.ts` (coloured dots), any other label the seller types is allowed.
- Show only what the seller acts on. Detail (all Jev answers) sits behind a collapsible, with highlights inline.
- One accent, `brand` (violet): the shop's reply bubbles and the Jev mark. Status colours only next to a text label.
- shadcn semantic tokens from `apps/web/src/index.css` only (`bg-sidebar`, `text-muted-foreground`, `bg-success`,
  `bg-warning`); no raw colours. Cards only for standalone screens (the token page) and settings groups.
- Base text 13px, `text-xs` for secondary lines, `tabular-nums` for money and percentages.
- Money is `Rs 52,000` (`lib/format.ts`); times are short in tables ("5m") and relative in sheets.
- Motion 100–240 ms; `prefers-reduced-motion` turns it off (`index.css`).

## Code

- Styles are Tailwind classes inline in JSX, `cn()` from `@/lib/utils`. No class variables, no app CSS classes.
- shadcn parts keep their default look; pass layout classes only. Add registry parts with
  `cd apps/web && bunx shadcn@4 add <name>` (style `base-nova`, on `@base-ui/react`).
- State hooks are `data-*` attributes (`data-status`, `data-yes`, `data-live`), styled with `data-[…]:` / `in-data-[…]:`.
  Tests query by role, text or data attribute.
- Server data only through TanStack Query and the generated options (`getStateOptions`, `runTickMutation`, …).
  Live updates invalidate `getStateQueryKey()`; do not keep server data in component state.
- Forms: TanStack Form with a zod schema from `lib/schemas.ts` (`validators.onChange`), fields through
  `FormInput`/`FormTextarea` (`components/common/FormFields.tsx`, shadcn `Field`). Saves are generated mutations, then
  `refreshDashboard()` and a sonner toast; the server re-validates and answers 422 with a message.
- Folder layout: `app/` (root, providers), `api/` (client setup, `generated/`), `components/ui/` (shadcn),
  `app/shell/` (sidebar, layout), `features/<feature>/` (page, sheet, parts), `<feature>Lib.ts` for pure helpers, `lib/` for app-wide helpers.
- Tests: `bun test` with happy-dom and Testing Library, next to the file (`*.test.ts(x)`).
