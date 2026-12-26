import { createRouter, createWebHistory } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import { reportGuard } from '@/features/reports/registry'
import AppLayout from '@/layouts/AppLayout.vue'

export const router = createRouter({
  history: createWebHistory(),
  // Wait for the outgoing page to fade (page transition, out-in) before scrolling,
  // otherwise a restored position is applied to the old page.
  scrollBehavior: (_to, _from, saved) =>
    new Promise((resolve) => setTimeout(() => resolve(saved ?? { top: 0 }), 130)),
  routes: [
    {
      path: '/login',
      component: () => import('@/features/auth/LoginPage.vue'),
      meta: { public: true },
    },
    {
      path: '/',
      component: AppLayout,
      children: [
        { path: '', component: () => import('@/features/dashboard/DashboardPage.vue') },
        { path: 'orders', component: () => import('@/features/orders/OrdersPage.vue') },
        { path: 'orders/new', component: () => import('@/features/orders/OrderFormPage.vue') },
        {
          path: 'orders/:id',
          component: () => import('@/features/orders/OrderDetailPage.vue'),
          props: (r) => ({ id: Number(r.params.id) }),
        },
        {
          path: 'orders/:id/edit',
          component: () => import('@/features/orders/OrderFormPage.vue'),
          props: (r) => ({ id: Number(r.params.id) }),
        },
        {
          path: 'orders/:id/receipt',
          component: () => import('@/features/orders/ReceiptFormPage.vue'),
          props: (r) => ({ id: Number(r.params.id) }),
        },
        { path: 'vehicles', component: () => import('@/features/vehicles/VehiclesPage.vue') },
        {
          path: 'vehicles/:id',
          component: () => import('@/features/vehicles/VehicleDetailPage.vue'),
          props: (r) => ({ id: Number(r.params.id) }),
        },
        { path: 'customers', component: () => import('@/features/customers/CustomersPage.vue') },
        { path: 'expenses', component: () => import('@/features/expenses/ExpensesPage.vue') },
        {
          path: 'receivables',
          component: () => import('@/features/receivables/ReceivablesPage.vue'),
        },
        { path: 'reports', component: () => import('@/features/reports/ReportsHome.vue') },
        {
          path: 'reports/:type',
          component: () => import('@/features/reports/ReportDetailPage.vue'),
          props: true,
          beforeEnter: (to) => {
            const r = reportGuard(to)
            return r === true ? true : { path: r.path, query: to.query }
          },
        },
        { path: 'settings', component: () => import('@/features/settings/SettingsPage.vue') },
        { path: 'history', component: () => import('@/features/settings/HistoryPage.vue') },
        { path: 'more', component: () => import('@/layouts/MorePage.vue') },
      ],
    },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
})

router.beforeEach(async (to) => {
  if (to.meta.public) return true
  const user = await useAuth().ensure()
  if (!user) return { path: '/login', query: to.fullPath === '/' ? {} : { next: to.fullPath } }
  return true
})
