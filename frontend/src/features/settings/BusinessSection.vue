<script setup lang="ts">
import { reactive, watch } from 'vue'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import { useSettings, useSettingsMutations } from './api'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
const { data } = useSettings()
const form = reactive({ businessName: '', address: '', phone: '' })
watch(
  data,
  (s) => {
    if (s)
      Object.assign(form, {
        businessName: s.businessName,
        address: s.address ?? '',
        phone: s.phone ?? '',
      })
  },
  { immediate: true },
)
const { saveSettings } = useSettingsMutations()
const { busy, error, run } = useSubmit()

function submit() {
  return run(
    () =>
      saveSettings.mutateAsync({
        businessName: form.businessName,
        address: form.address || null,
        phone: form.phone || null,
      }),
    'Data usaha disimpan',
  )
}
</script>

<template>
  <section class="card p-4 lg:p-5">
    <h2 class="font-bold">Data usaha</h2>
    <p class="mb-4 text-sm text-muted">Dipakai sebagai kop laporan yang dicetak dan file Excel.</p>
    <form class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <fieldset :disabled="!auth.isAdmin" class="flex flex-col gap-4 disabled:opacity-70">
        <AppInput v-model="form.businessName" label="Nama usaha" required />
        <AppInput v-model="form.address" label="Alamat" multiline />
        <AppInput v-model="form.phone" label="Telepon" inputmode="tel" />
      </fieldset>
      <AppButton v-if="auth.isAdmin" type="submit" :loading="busy" class="self-start">
        Simpan
      </AppButton>
      <p v-else class="text-xs text-muted">Hanya Admin yang bisa mengubah data usaha.</p>
    </form>
  </section>
</template>
