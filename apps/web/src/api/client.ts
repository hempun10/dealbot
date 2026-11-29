import { client } from '@/api/generated/client.gen'

const TOKEN_KEY = 'dealbot:token'
export const UNAUTHORIZED_EVENT = 'dealbot:unauthorized'

/**
 * The seller opens `/dashboard/#token=…` once: the fragment never reaches the server, and the token stays in this
 * browser's localStorage.
 */
export function readToken(): string | null {
  const fromLink = new URLSearchParams(window.location.hash.slice(1)).get('token')
  if (fromLink) {
    localStorage.setItem(TOKEN_KEY, fromLink)
    history.replaceState(null, '', window.location.pathname + window.location.search)
  }
  return localStorage.getItem(TOKEN_KEY)
}

export function saveToken(token: string) {
  localStorage.setItem(TOKEN_KEY, token)
}

client.setConfig({ auth: () => localStorage.getItem(TOKEN_KEY) ?? undefined })

client.interceptors.response.use((response) => {
  if (response.status === 401) {
    localStorage.removeItem(TOKEN_KEY)
    window.dispatchEvent(new Event(UNAUTHORIZED_EVENT))
  }
  return response
})
