<script setup lang="ts">
import { ChevronRight, History } from 'lucide-vue-next'
import InstallSection from '@/features/install/InstallSection.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import BusinessSection from './BusinessSection.vue'
import CategoriesSection from './CategoriesSection.vue'
import PushSection from './PushSection.vue'
import ThemeSection from './ThemeSection.vue'
import UsersSection from './UsersSection.vue'
</script>

<template>
  <PageHeader title="Pengaturan" />
  <div class="stagger grid grid-cols-1 gap-4 lg:grid-cols-2 lg:items-start">
    <div class="flex flex-col gap-4">
      <ThemeSection />
      <InstallSection />
      <PushSection />
      <BusinessSection />
      <RouterLink to="/history" class="card flex items-center gap-3 p-4 font-semibold">
        <span class="grid size-9 place-items-center rounded-xl bg-primary-50 text-accent">
          <History class="size-[18px]" />
        </span>
        <span class="flex-1">Riwayat perubahan</span>
        <ChevronRight class="size-4 text-muted" />
      </RouterLink>
    </div>
    <div class="flex flex-col gap-4">
      <UsersSection />
      <CategoriesSection />
    </div>
  </div>
</template>
