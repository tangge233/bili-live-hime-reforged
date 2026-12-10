<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();

defineEmits<{
  collapse: [];
}>();
</script>

<template>
  <div class="flex min-w-0 flex-1 items-center gap-2">
    <div class="min-w-0 flex-1">
      <h2 class="truncate text-sm font-semibold text-highlighted">
        {{ title }}
      </h2>
      <p v-if="description" class="truncate text-[10px] text-muted">
        {{ description }}
      </p>
    </div>
    <UButton
      color="neutral"
      variant="soft"
      size="xs"
      icon="i-lucide-chevron-down"
      label="收起"
      aria-label="收起面板"
      @click="$emit('collapse')" />
  </div>
</template>
