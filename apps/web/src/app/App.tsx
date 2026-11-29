import { useEffect, useState } from 'react'
import { BrowserRouter, Navigate, Route, Routes } from 'react-router'
import { readToken, UNAUTHORIZED_EVENT } from '@/api/client'
import { AppShell } from '@/app/shell/AppShell'
import { TokenPage } from '@/app/TokenPage'
import { ConversationsPage } from '@/features/buyers/ConversationsPage'
import { InboxPage } from '@/features/inbox/InboxPage'
import { SettingsPage } from '@/features/settings/SettingsPage'
import { StockPage } from '@/features/stock/StockPage'
import { WaitlistPage } from '@/features/waitlist/WaitlistPage'

export default function App() {
  const [token, setToken] = useState(readToken)

  useEffect(() => {
    const signedOut = () => setToken(null)
    window.addEventListener(UNAUTHORIZED_EVENT, signedOut)
    return () => window.removeEventListener(UNAUTHORIZED_EVENT, signedOut)
  }, [])

  if (!token) return <TokenPage onToken={setToken} />
  return (
    <BrowserRouter basename="/dashboard">
      <Routes>
        <Route element={<AppShell />}>
          <Route index element={<Navigate to="/inbox" replace />} />
          <Route path="inbox" element={<InboxPage />} />
          <Route path="conversations" element={<ConversationsPage />} />
          <Route path="stock" element={<StockPage />} />
          <Route path="waitlist" element={<WaitlistPage />} />
          <Route path="settings" element={<SettingsPage />} />
          <Route path="*" element={<Navigate to="/inbox" replace />} />
        </Route>
      </Routes>
    </BrowserRouter>
  )
}
