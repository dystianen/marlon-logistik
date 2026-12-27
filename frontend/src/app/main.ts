import '@/styles/main.css'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createApp } from 'vue'
import { useAuth } from '@/features/auth/store'
import { listenForInstall } from '@/features/install/useInstall'
import { startTheme } from '@/shared/lib/theme'
import { setUnauthorizedHandler } from '@/shared/api/client'
import { queryClient } from '@/shared/api/queryClient'
import App from './App.vue'
import { router } from './router'

const app = createApp(App)
const pinia = createPinia()
app.use(pinia).use(router).use(VueQueryPlugin, { queryClient })

setUnauthorizedHandler(() => {
  const auth = useAuth(pinia)
  if (auth.user) {
    auth.setUser(null)
    queryClient.clear()
    void router.replace({ path: '/login', query: { next: router.currentRoute.value.fullPath } })
  }
})

listenForInstall()
startTheme()
app.mount('#app')
