import { useQuery, type QueryClient } from '@tanstack/react-query'
import { useSearchParams } from 'react-router'
import { getStateOptions, getStateQueryKey } from '@/api/generated/@tanstack/react-query.gen'

/** Everything the lists show; one request, kept fresh by the live stream. */
export function useDashboardState() {
  return useQuery(getStateOptions())
}

/** Reloads the lists and any open conversation (photos stay cached). */
export function refreshDashboard(queryClient: QueryClient) {
  void queryClient.invalidateQueries({ queryKey: getStateQueryKey() })
  void queryClient.invalidateQueries({ predicate: (query) => (query.queryKey[0] as { _id?: string })?._id === 'getConversation' })
}

/** Errors from the API are plain text (422) or empty. */
export function errorText(error: unknown, fallback: string): string {
  return typeof error === 'string' && error ? error : fallback
}

/** The buyer and item sheets are `?buyer=<id>` and `?item=<code>`, so any page can open them and links survive reloads. */
export function useSheets() {
  const [params, setParams] = useSearchParams()
  const open = (key: 'buyer' | 'item', value: string | null) =>
    setParams(
      (previous) => {
        const next = new URLSearchParams(previous)
        next.delete('buyer')
        next.delete('item')
        if (value != null) next.set(key, value)
        return next
      },
      { replace: value == null },
    )
  return {
    buyerId: Number(params.get('buyer')) || null,
    itemCode: params.get('item'),
    openBuyer: (id: number) => open('buyer', String(id)),
    openItem: (code: string) => open('item', code),
    close: () => open('buyer', null),
  }
}
