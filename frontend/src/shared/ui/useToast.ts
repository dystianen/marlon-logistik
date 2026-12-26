import { ref } from 'vue'

export interface ToastItem {
  id: number
  message: string
  tone: 'success' | 'error'
}

const items = ref<ToastItem[]>([])
let next = 1

export function useToast() {
  function show(message: string, tone: ToastItem['tone'] = 'success') {
    const id = next++
    items.value.push({ id, message, tone })
    setTimeout(() => {
      items.value = items.value.filter((t) => t.id !== id)
    }, 3200)
  }
  return {
    items,
    success: (m: string) => show(m, 'success'),
    error: (m: string) => show(m, 'error'),
  }
}
