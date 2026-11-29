# Dealbot dashboard

React 19 + TypeScript + Vite, Tailwind v4, shadcn/ui on Base UI (style `base-nova`), TanStack Query, React Compiler.
The server embeds `dist/` and serves it at `/dashboard`. Conventions: [`.ai/UI_CONVENTIONS.md`](../../.ai/UI_CONVENTIONS.md).

```bash
bun run dev           # http://127.0.0.1:3003/dashboard/ (proxies /api to 127.0.0.1:3002)
bun run build         # tsc -b && vite build
bun run test          # bun test src
bun run lint          # oxlint
bun run api:generate  # src/api/openapi.json -> src/api/generated (just api runs the server side too)
```

Sign in by opening `/dashboard/#token=<DEALBOT_DASHBOARD_TOKEN>` once; the token stays in localStorage.
