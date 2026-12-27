<script setup lang="ts">
import mark from '@/assets/logo-mark.png'

/** The truck logo, drawn in `currentColor` so it fits light and dark tiles. */
const style = {
  maskImage: `url(${mark})`,
  WebkitMaskImage: `url(${mark})`,
}
</script>

<template>
  <span
    role="img"
    aria-label="Logo"
    class="inline-block aspect-[445/225] bg-current [mask-position:center] [mask-repeat:no-repeat] [mask-size:contain]"
    :style="style"
  />
</template>
