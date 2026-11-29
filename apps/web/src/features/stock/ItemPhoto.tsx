import { useQuery } from '@tanstack/react-query'
import { ImageIcon } from 'lucide-react'
import { getItemPhoto } from '@/api/generated/sdk.gen'
import { cn } from '@/lib/utils'

/**
 * A listing photo, fetched with the dashboard token (an <img> cannot send it) and shown from a blob URL. Photos come
 * from Telegram through the file connector; without it the server answers 404 and a placeholder shows.
 */
export function ItemPhoto({ code, index = 0, className }: { code: string; index?: number; className?: string }) {
  const { data: url } = useQuery({
    queryKey: ['item-photo', code, index],
    queryFn: async () => {
      const { data } = await getItemPhoto({ path: { code, index }, parseAs: 'blob', throwOnError: true })
      // The OpenAPI body is "bytes"; with parseAs: 'blob' the client returns a Blob.
      return URL.createObjectURL(data as unknown as Blob)
    },
    staleTime: Infinity,
    retry: false,
  })
  return (
    <span className={cn('grid shrink-0 place-items-center overflow-hidden rounded-md bg-muted text-muted-foreground', className)}>
      {url ? <img src={url} alt="" className="size-full object-cover" /> : <ImageIcon className="size-4" aria-hidden />}
    </span>
  )
}
