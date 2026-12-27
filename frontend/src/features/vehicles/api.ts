import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type {
  DueTax,
  Maintenance,
  Tax,
  TaxKind,
  Trip,
  Vehicle,
  VehicleCategory,
  VehicleDetail,
} from '@/shared/api/types'

export interface VehicleInput {
  plate: string
  kind: string | null
  year: number | null
  notes: string | null
  active: boolean
  category: VehicleCategory
}

export interface TripInput {
  date: string
  destination: string
  amount: number
  notes: string | null
}

export interface MaintenanceInput {
  date: string
  description: string
  cost: number
  workshop: string | null
  odometer: number | null
}

export interface TaxInput {
  kind: TaxKind
  dueDate: string
  paidDate: string | null
  cost: number
}

export const useVehicles = (active?: MaybeRefOrGetter<boolean | undefined>) =>
  useQuery({
    queryKey: computed(() => ['vehicles', 'list', toValue(active) ?? 'all']),
    queryFn: () => api<Vehicle[]>('GET', withQuery('/vehicles', { active: toValue(active) })),
  })

export const useVehicle = (id: MaybeRefOrGetter<number>) =>
  useQuery({
    queryKey: computed(() => ['vehicles', 'detail', toValue(id)]),
    queryFn: () => api<VehicleDetail>('GET', `/vehicles/${toValue(id)}`),
    // 0 = no truck picked yet (e.g. the dashboard's quick maintenance form).
    enabled: computed(() => toValue(id) > 0),
  })

export const useDueTaxes = () =>
  useQuery({ queryKey: ['taxes', 'due'], queryFn: () => api<DueTax[]>('GET', '/taxes/due') })

/** Everything that can change after a vehicle-related save. */
function useInvalidate() {
  const qc = useQueryClient()
  return () =>
    Promise.all(
      ['vehicles', 'taxes', 'dashboard', 'reports', 'orders'].map((k) =>
        qc.invalidateQueries({ queryKey: [k] }),
      ),
    )
}

export function useVehicleMutations() {
  const invalidate = useInvalidate()
  const opts = { onSuccess: invalidate }
  return {
    save: useMutation({
      mutationFn: ({ id, input }: { id?: number; input: VehicleInput }) =>
        id
          ? api<Vehicle>('PATCH', `/vehicles/${id}`, input)
          : api<Vehicle>('POST', '/vehicles', input),
      ...opts,
    }),
    remove: useMutation({ mutationFn: (id: number) => api('DELETE', `/vehicles/${id}`), ...opts }),
    saveMaintenance: useMutation({
      mutationFn: ({
        vehicleId,
        id,
        input,
      }: {
        vehicleId: number
        id?: number
        input: MaintenanceInput
      }) =>
        id
          ? api<Maintenance>('PATCH', `/maintenances/${id}`, input)
          : api<Maintenance>('POST', `/vehicles/${vehicleId}/maintenances`, input),
      ...opts,
    }),
    removeMaintenance: useMutation({
      mutationFn: (id: number) => api('DELETE', `/maintenances/${id}`),
      ...opts,
    }),
    saveTax: useMutation({
      mutationFn: ({
        vehicleId,
        id,
        input,
      }: {
        vehicleId: number
        id?: number
        input: TaxInput
      }) =>
        id
          ? api<Tax>('PATCH', `/taxes/${id}`, input)
          : api<Tax>('POST', `/vehicles/${vehicleId}/taxes`, input),
      ...opts,
    }),
    payTax: useMutation({
      mutationFn: ({ id, paidDate, cost }: { id: number; paidDate: string; cost: number }) =>
        api<{ tax: Tax; suggestedNext: { kind: TaxKind; dueDate: string } }>(
          'POST',
          `/taxes/${id}/pay`,
          {
            paidDate,
            cost,
          },
        ),
      ...opts,
    }),
    removeTax: useMutation({ mutationFn: (id: number) => api('DELETE', `/taxes/${id}`), ...opts }),
    saveTrip: useMutation({
      mutationFn: ({
        vehicleId,
        id,
        input,
      }: {
        vehicleId: number
        id?: number
        input: TripInput
      }) =>
        id
          ? api<Trip>('PATCH', `/trips/${id}`, input)
          : api<Trip>('POST', `/vehicles/${vehicleId}/trips`, input),
      ...opts,
    }),
    removeTrip: useMutation({ mutationFn: (id: number) => api('DELETE', `/trips/${id}`), ...opts }),
  }
}
