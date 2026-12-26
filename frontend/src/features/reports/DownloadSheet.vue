<script setup lang="ts">
import { Download, FileSpreadsheet, Files, Printer } from 'lucide-vue-next'
import { ref } from 'vue'
import Modal from '@/shared/ui/Modal.vue'

/** "Unduh" button and its sheet: print/PDF, Excel for this report, Excel for all. */
const props = defineProps<{
  /** Excel report name, or null on the reports home. */
  report: string | null
  /** Query string with the period (`month=…`, `from=…&to=…`, `year=…`). */
  query: string
  printable?: boolean
  /** Reports home: print every report in one document (the parent prepares it). */
  printAll?: boolean
}>()
const emit = defineEmits<{ 'print-all': [] }>()
const open = ref(false)

function printEverything() {
  open.value = false
  emit('print-all')
}

function go(href: string) {
  open.value = false
  window.location.href = href
}
function print() {
  open.value = false
  setTimeout(() => window.print(), 300)
}
const excel = (report: string) =>
  `/api/reports/export.xlsx?report=${report}${props.query ? `&${props.query}` : ''}`
</script>

<template>
  <button
    type="button"
    class="press no-print inline-flex h-10 items-center gap-2 rounded-full border border-line bg-surface px-4 text-sm font-semibold"
    @click="open = true"
  >
    <Download class="size-4" />Unduh
  </button>
  <Modal v-model="open" title="Unduh laporan">
    <div class="-mx-2 flex flex-col">
      <button
        v-if="printAll"
        type="button"
        class="press flex items-center gap-3 rounded-2xl px-2 py-3 text-left hover:bg-bg"
        @click="printEverything"
      >
        <span class="grid size-10 place-items-center rounded-xl bg-primary-50 text-primary-800">
          <Printer class="size-5" />
        </span>
        <span>
          <span class="block font-semibold">Cetak / Simpan PDF semua laporan</span>
          <span class="block text-xs text-muted">
            Ringkasan, laba rugi, per truk, DO, piutang, pengeluaran
          </span>
        </span>
      </button>
      <button
        v-if="printable"
        type="button"
        class="press flex items-center gap-3 rounded-2xl px-2 py-3 text-left hover:bg-bg"
        @click="print"
      >
        <span class="grid size-10 place-items-center rounded-xl bg-primary-50 text-primary-800">
          <Printer class="size-5" />
        </span>
        <span>
          <span class="block font-semibold">Cetak / Simpan PDF</span>
          <span class="block text-xs text-muted">Pilih "Simpan sebagai PDF" di jendela cetak</span>
        </span>
      </button>
      <button
        v-if="report"
        type="button"
        class="press flex items-center gap-3 rounded-2xl px-2 py-3 text-left hover:bg-bg"
        @click="go(excel(report))"
      >
        <span class="grid size-10 place-items-center rounded-xl bg-primary-50 text-primary-800">
          <FileSpreadsheet class="size-5" />
        </span>
        <span>
          <span class="block font-semibold">Excel laporan ini</span>
          <span class="block text-xs text-muted">File .xlsx, angka bisa diolah</span>
        </span>
      </button>
      <button
        type="button"
        class="press flex items-center gap-3 rounded-2xl px-2 py-3 text-left hover:bg-bg"
        @click="go(excel('all'))"
      >
        <span class="grid size-10 place-items-center rounded-xl bg-primary-50 text-primary-800">
          <Files class="size-5" />
        </span>
        <span>
          <span class="block font-semibold">Excel semua laporan</span>
          <span class="block text-xs text-muted"
            >Laba rugi, per truk, DO, piutang, pengeluaran</span
          >
        </span>
      </button>
    </div>
  </Modal>
</template>
