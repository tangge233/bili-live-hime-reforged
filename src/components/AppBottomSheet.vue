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
    :title="props.title"
    :description="props.description"
    :ui="{
      overlay:
        'fixed inset-x-0 bottom-0 top-10 bg-black/40 backdrop-blur-[2px] dark:bg-black/60',
      content:
        'fixed inset-x-0 bottom-0 h-[80vh] min-h-[420px] overflow-hidden rounded-t-2xl border-t border-default bg-default shadow-[0_-16px_40px_rgba(0,0,0,0.18)] dark:shadow-[0_-16px_40px_rgba(0,0,0,0.55)]',
      header: 'min-h-0 px-3 pt-2 pb-1.5',
      body: props.bodyClass,
      footer: props.footerClass,
    }">
    <template #header="{ close }">
      <div class="flex w-full min-w-0 flex-col">
        <div
          aria-hidden="true"
          class="mx-auto mb-1.5 h-1 w-10 rounded-full bg-accented" />
        <SlideoverHeader
          :title="props.title"
          :description="props.description"
          @back="close" />
      </div>
    </template>

    <template #body="{ close }">
      <slot :close="close" />
    </template>

    <template v-if="$slots.footer" #footer>
      <slot name="footer" />
    </template>
  </USlideover>
</template>
