// Generates the typed API client (src/api/generated) from the server's OpenAPI description.
//   bun run scripts/generate-api.ts [openapi.json] [output dir]
import { createClient } from '@hey-api/openapi-ts'

const [input = 'src/api/openapi.json', output = 'src/api/generated'] = Bun.argv.slice(2)

await createClient({
  input,
  output: { path: output, clean: true },
  // Same origin: the server serves the dashboard and the API.
  plugins: [{ name: '@hey-api/client-fetch', baseUrl: false }, '@hey-api/typescript', '@hey-api/sdk', '@tanstack/react-query'],
  logs: { level: 'silent', file: false },
})
