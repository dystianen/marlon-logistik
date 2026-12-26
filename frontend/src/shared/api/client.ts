export class ApiError extends Error {
  status: number
  code: string

  constructor(status: number, code: string, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
  }
}

type Handler = () => void
let onUnauthorized: Handler | null = null

/** Called on every 401 response (session expired / not signed in). */
export function setUnauthorizedHandler(fn: Handler | null): void {
  onUnauthorized = fn
}

function fallbackMessage(status: number): string {
  if (status === 401) return 'Sesi berakhir, silakan masuk lagi'
  if (status === 404) return 'Data tidak ditemukan'
  if (status === 413) return 'Ukuran file terlalu besar'
  if (status >= 500) return 'Terjadi kesalahan di server, coba lagi'
  return 'Permintaan gagal'
}

async function send(method: string, path: string, init: RequestInit): Promise<Response> {
  let res: Response
  try {
    res = await fetch(`/api${path}`, { ...init, method, credentials: 'include' })
  } catch {
    throw new ApiError(0, 'network', 'Tidak ada koneksi internet. Coba lagi.')
  }
  if (res.status === 401) onUnauthorized?.()
  if (!res.ok) {
    let code = res.status === 401 ? 'unauthorized' : 'internal'
    let message = fallbackMessage(res.status)
    try {
      const data = (await res.json()) as { error?: unknown; message?: unknown }
      if (typeof data.error === 'string') code = data.error
      if (typeof data.message === 'string' && data.message) message = data.message
    } catch {
      // Non-JSON error body: keep the fallback.
    }
    throw new ApiError(res.status, code, message)
  }
  return res
}

/** Appends a query string, skipping null/undefined/empty values. */
export function withQuery(
  path: string,
  params: Record<string, string | number | boolean | null | undefined>,
): string {
  const q = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) {
    if (v !== null && v !== undefined && v !== '') q.set(k, String(v))
  }
  const s = q.toString()
  return s ? `${path}?${s}` : path
}

/** JSON request to `/api{path}`. Mutating methods always send a JSON body. */
export async function api<T>(method: string, path: string, body?: unknown): Promise<T> {
  const m = method.toUpperCase()
  const headers: Record<string, string> = { Accept: 'application/json' }
  const init: RequestInit = { headers }
  if (m === 'POST' || m === 'PUT' || m === 'PATCH') {
    headers['Content-Type'] = 'application/json'
    init.body = JSON.stringify(body ?? {})
  }
  const res = await send(m, path, init)
  if (res.status === 204) return undefined as T
  const text = await res.text()
  return (text ? JSON.parse(text) : undefined) as T
}

/** Uploads raw bytes (e.g. a photo) with the given content type. */
export async function apiUpload<T>(path: string, blob: Blob, contentType: string): Promise<T> {
  const res = await send('POST', path, { headers: { 'Content-Type': contentType }, body: blob })
  return (await res.json()) as T
}
