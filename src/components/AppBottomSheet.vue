<script setup lang="ts">
import SlideoverHeader from "@/components/SlideoverHeader.vue";

const open = defineModel<boolean>("open", { default: false });

const props = withDefaults(
  defineProps<{
    title: string;
    description?: string;
    bodyClass?: string;
    footerClass?: string;
  }>(),
  {
    bodyClass: "space-y-4 p-3",
    footerClass: "p-3",
  },
);
</script>

<template>
  <USlideover
    v-model:open="open"
    side="bottom"
    :close="false"
    :modal="false"
    :title="props.title"
    :description="props.description"
    :ui="{
      overlay:
        'fixed inset-x-0 bottom-0 top-10! bg-black/40 backdrop-blur-[2px] dark:bg-black/60 data-[state=open]:animate-[fade-in_240ms_cubic-bezier(0.16,1,0.3,1)] data-[state=closed]:animate-[fade-out_180ms_cubic-bezier(0.4,0,1,1)]',
      content:
        'fixed inset-x-0 bottom-0 h-[80vh] min-h-[420px] overflow-hidden rounded-t-2xl border-t border-default bg-default shadow-[0_-16px_40px_rgba(0,0,0,0.18)] dark:shadow-[0_-16px_40px_rgba(0,0,0,0.55)] data-[state=open]:animate-[slide-in-from-bottom_300ms_cubic-bezier(0.16,1,0.3,1)] data-[state=closed]:animate-[slide-out-to-bottom_220ms_cubic-bezier(0.4,0,0.2,1)]',
      header: 'min-h-0 px-4 py-2',
      body: props.bodyClass,
      footer: props.footerClass,
    }">
    <template #header="{ close }">
      <SlideoverHeader
        :title="props.title"
        :description="props.description"
        @collapse="close" />
    </template>

    <template #body="{ close }">
      <slot name="body" :close="close" />
    </template>

    <template v-if="$slots.footer" #footer>
      <slot name="footer" />
    </template>
  </USlideover>
</template>
