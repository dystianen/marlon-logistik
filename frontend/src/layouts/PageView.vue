<script setup lang="ts">
/**
 * Routed page with the page transition. Pages have several root nodes, so each
 * one is wrapped in an element the transition can animate.
 */
</script>

<template>
  <RouterView v-slot="{ Component, route }">
    <Transition name="page" mode="out-in">
      <div :key="route.path" class="page-root">
        <component :is="Component" />
      </div>
    </Transition>
  </RouterView>
</template>
