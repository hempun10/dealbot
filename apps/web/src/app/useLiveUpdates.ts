import { useQueryClient } from '@tanstack/react-query'
import { useEffect, useState } from 'react'
import { getEvents } from '@/api/generated/sdk.gen'
import { refreshDashboard } from '@/lib/queries'

/**
 * Listens to `/api/events` and reloads the dashboard on every event. The server sends `ready` on connect, so a
 * reconnect (the Sprite cold-booted, the laptop slept) catches up. Returns whether the stream is connected.
 */
export function useLiveUpdates(): boolean {
  const queryClient = useQueryClient()
  const [live, setLive] = useState(false)

  useEffect(() => {
    const controller = new AbortController()
    const listen = async () => {
      const { stream } = await getEvents({
        signal: controller.signal,
        sseMaxRetryDelay: 10_000,
        onSseError: () => setLive(false),
      })
      for await (const _event of stream) {
        setLive(true)
        refreshDashboard(queryClient)
      }
    }
    void listen().catch(() => setLive(false))
    return () => controller.abort()
  }, [queryClient])

  return live
}
