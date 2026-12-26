<script setup lang="ts">
import { watchEffect } from 'vue'
import { useBusinessName } from '@/shared/api/useAppConfig'
import Toast from '@/shared/ui/Toast.vue'

const businessName = useBusinessName()
watchEffect(() => (document.title = businessName.value))
</script>

<template>
  <RouterView />
  <Toast />
</template>
