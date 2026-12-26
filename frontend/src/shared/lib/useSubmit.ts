import { ref } from 'vue'
import { ApiError } from '@/shared/api/client'
import { useToast } from '@/shared/ui/useToast'

/**
 * Runs a save/delete action: tracks `busy`, keeps the server's message in `error`
 * (shown under the form as-is) and shows a toast on success.
 */
export function useSubmit() {
  const busy = ref(false)
  const error = ref<string | null>(null)
  const toast = useToast()

  async function run<T>(fn: () => Promise<T>, success?: string): Promise<T | undefined> {
    busy.value = true
    error.value = null
    try {
      const result = await fn()
      if (success) toast.success(success)
      return result
    } catch (e) {
      error.value = e instanceof ApiError ? e.message : 'Terjadi kesalahan, coba lagi'
      return undefined
    } finally {
      busy.value = false
    }
  }

  return { busy, error, run }
}
