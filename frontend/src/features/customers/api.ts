import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { api } from '@/shared/api/client'
import type { Customer } from '@/shared/api/types'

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
