import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { api } from '@/shared/api/client'
import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import type { Customer, Deposit, DepositSummary, PaymentMethod } from '@/shared/api/types'

export interface CustomerInput {
  name: string
  phone: string | null
  address: string | null
}

export const useCustomers = () =>
  useQuery({ queryKey: ['customers'], queryFn: () => api<Customer[]>('GET', '/customers') })

export function useCustomerMutations() {
  const qc = useQueryClient()
  const onSuccess = () =>
    Promise.all(
      ['customers', 'orders', 'receivables'].map((k) => qc.invalidateQueries({ queryKey: [k] })),
    )
  return {
    save: useMutation({
      mutationFn: ({ id, input }: { id?: number; input: CustomerInput }) =>
        id
          ? api<Customer>('PATCH', `/customers/${id}`, input)
          : api<Customer>('POST', '/customers', input),
      onSuccess,
    }),
    remove: useMutation({
      mutationFn: (id: number) => api('DELETE', `/customers/${id}`),
      onSuccess,
    }),
  }
}

export interface DepositInput {
  date: string
  amount: number
  method: PaymentMethod
  notes: string | null
}

export const useDeposits = (customerId: MaybeRefOrGetter<number | null>) =>
  useQuery({
    queryKey: computed(() => ['customers', 'deposits', toValue(customerId)]),
    queryFn: () => api<DepositSummary>('GET', `/customers/${toValue(customerId)}/deposits`),
    enabled: computed(() => toValue(customerId) !== null),
  })

export function useDepositMutations() {
  const qc = useQueryClient()
  // A deposit can pay open DOs, so everything money-related may change.
  const onSuccess = () =>
    Promise.all(
      ['customers', 'orders', 'receivables', 'dashboard', 'reports'].map((k) =>
        qc.invalidateQueries({ queryKey: [k] }),
      ),
    )
  return {
    save: useMutation({
      mutationFn: ({
        customerId,
        id,
        input,
      }: {
        customerId: number
        id?: number
        input: DepositInput
      }) =>
        id
          ? api<Deposit>('PATCH', `/deposits/${id}`, input)
          : api<Deposit>('POST', `/customers/${customerId}/deposits`, input),
      onSuccess,
    }),
    remove: useMutation({
      mutationFn: (id: number) => api('DELETE', `/deposits/${id}`),
      onSuccess,
    }),
  }
}
