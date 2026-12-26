import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type { Expense, ExpenseCategory } from '@/shared/api/types'

export interface ExpenseInput {
  date: string
  categoryId: number
  amount: number
  description: string | null
  vehicleId: number | null
}

export interface ExpenseFilter {
  from?: string | null
  to?: string | null
  categoryId?: number | null
  vehicleId?: number | null
}

export const useCategories = () =>
  useQuery({
    queryKey: ['expense-categories'],
    queryFn: () => api<ExpenseCategory[]>('GET', '/expense-categories'),
  })

export const useExpenses = (filter: MaybeRefOrGetter<ExpenseFilter>) =>
  useQuery({
    queryKey: computed(() => ['expenses', toValue(filter)]),
    queryFn: () =>
      api<{ items: Expense[]; total: number }>(
        'GET',
        withQuery('/expenses', { ...toValue(filter) } as Record<string, string>),
      ),
  })

export function useExpenseMutations() {
  const qc = useQueryClient()
  const onSuccess = () =>
    Promise.all(
      ['expenses', 'expense-categories', 'dashboard', 'reports', 'vehicles'].map((k) =>
        qc.invalidateQueries({ queryKey: [k] }),
      ),
    )
  return {
    save: useMutation({
      mutationFn: ({ id, input }: { id?: number; input: ExpenseInput }) =>
        id
          ? api<Expense>('PATCH', `/expenses/${id}`, input)
          : api<Expense>('POST', '/expenses', input),
      onSuccess,
    }),
    remove: useMutation({
      mutationFn: (id: number) => api('DELETE', `/expenses/${id}`),
      onSuccess,
    }),
    saveCategory: useMutation({
      mutationFn: ({ id, name }: { id?: number; name: string }) =>
        id
          ? api<ExpenseCategory>('PATCH', `/expense-categories/${id}`, { name })
          : api<ExpenseCategory>('POST', '/expense-categories', { name }),
      onSuccess,
    }),
    removeCategory: useMutation({
      mutationFn: (id: number) => api('DELETE', `/expense-categories/${id}`),
      onSuccess,
    }),
  }
}
