import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type {
  DoStatus,
  OrderInput,
  OrderView,
  Payment,
  PaymentMethod,
  ReceiptInput,
  ReceiptView,
} from '@/shared/api/types'

export interface OrderFilter {
  status?: DoStatus | null
  vehicleId?: number | null
  customerId?: number | null
  from?: string | null
  to?: string | null
  q?: string | null
  shortage?: boolean | null
}

export interface PaymentInput {
  date: string
  amount: number
  method: PaymentMethod
  notes: string | null
}

export const useOrders = (filter: MaybeRefOrGetter<OrderFilter>) =>
  useQuery({
    queryKey: computed(() => ['orders', 'list', toValue(filter)]),
    queryFn: () =>
      api<OrderView[]>(
        'GET',
        withQuery('/orders', { ...toValue(filter) } as Record<string, string>),
      ),
  })

export const useOrder = (id: MaybeRefOrGetter<number>, enabled: MaybeRefOrGetter<boolean> = true) =>
  useQuery({
    queryKey: computed(() => ['orders', 'detail', toValue(id)]),
    queryFn: () => api<OrderView>('GET', `/orders/${toValue(id)}`),
    enabled: computed(() => toValue(enabled)),
  })

export const useReceipt = (
  id: MaybeRefOrGetter<number>,
  enabled: MaybeRefOrGetter<boolean> = true,
) =>
  useQuery({
    queryKey: computed(() => ['orders', 'receipt', toValue(id)]),
    queryFn: () => api<ReceiptView>('GET', `/orders/${toValue(id)}/receipt`),
    enabled: computed(() => toValue(enabled)),
  })

export const usePayments = (id: MaybeRefOrGetter<number>) =>
  useQuery({
    queryKey: computed(() => ['orders', 'payments', toValue(id)]),
    queryFn: () => api<Payment[]>('GET', `/orders/${toValue(id)}/payments`),
  })

/** Invalidates everything an order change can affect. */
export function useInvalidateOrders() {
  const qc = useQueryClient()
  return () =>
    Promise.all(
      ['orders', 'dashboard', 'reports', 'receivables', 'customers', 'vehicles'].map((k) =>
        qc.invalidateQueries({ queryKey: [k] }),
      ),
    )
}

export function useOrderMutations() {
  const invalidate = useInvalidateOrders()
  const opts = { onSuccess: invalidate }
  return {
    save: useMutation({
      mutationFn: ({ id, input }: { id?: number; input: OrderInput }) =>
        id
          ? api<OrderView>('PATCH', `/orders/${id}`, input)
          : api<OrderView>('POST', '/orders', input),
      ...opts,
    }),
    depart: useMutation({
      mutationFn: (id: number) => api<OrderView>('POST', `/orders/${id}/depart`),
      ...opts,
    }),
    cancel: useMutation({
      mutationFn: ({ id, reason }: { id: number; reason: string }) =>
        api<OrderView>('POST', `/orders/${id}/cancel`, { reason }),
      ...opts,
    }),
    remove: useMutation({ mutationFn: (id: number) => api('DELETE', `/orders/${id}`), ...opts }),
    saveReceipt: useMutation({
      mutationFn: ({ id, input }: { id: number; input: ReceiptInput }) =>
        api<ReceiptView>('PUT', `/orders/${id}/receipt`, input),
      ...opts,
    }),
    removeReceipt: useMutation({
      mutationFn: (id: number) => api('DELETE', `/orders/${id}/receipt`),
      ...opts,
    }),
    savePayment: useMutation({
      mutationFn: ({
        orderId,
        id,
        input,
      }: {
        orderId: number
        id?: number
        input: PaymentInput
      }) =>
        id
          ? api<Payment>('PATCH', `/payments/${id}`, input)
          : api<Payment>('POST', `/orders/${orderId}/payments`, input),
      ...opts,
    }),
    removePayment: useMutation({
      mutationFn: (id: number) => api('DELETE', `/payments/${id}`),
      ...opts,
    }),
  }
}
