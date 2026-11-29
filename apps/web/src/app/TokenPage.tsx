import { useState, type SubmitEvent } from 'react'
import { saveToken } from '@/api/client'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'

export function TokenPage({ onToken }: { onToken: (token: string) => void }) {
  const [token, setToken] = useState('')

  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()
    saveToken(token.trim())
    onToken(token.trim())
  }

  return (
    <main className="grid min-h-svh place-items-center p-4">
      <Card className="w-full max-w-sm">
        <CardHeader>
          <CardTitle>🤝 Dealbot</CardTitle>
          <CardDescription>
            Paste the dashboard token, or open the link from <code className="font-mono">just dashboard</code>.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <form onSubmit={submit} className="grid gap-3">
            <Input type="password" aria-label="Dashboard token" autoComplete="off" value={token} onChange={(e) => setToken(e.target.value)} />
            <Button type="submit" disabled={token.trim().length < 16}>Open dashboard</Button>
          </form>
        </CardContent>
      </Card>
    </main>
  )
}
