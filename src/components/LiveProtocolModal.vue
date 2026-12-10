<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  accept: [];
  cancel: [];
}>();

const PROTOCOL_URL =
  "https://live.bilibili.com/p/html/live-app-help/index.html#/live-protocol";

function openExternal(url: string) {
  void openUrl(url).catch((error) => {
    console.error("Failed to open link:", error);
  });
}
</script>

<template>
  <UModal
    :open="open"
    :close="false"
    title="直播服务协议"
    description="首次开播前，请阅读并同意以下协议"
    :ui="{
      overlay:
        'fixed inset-x-0 bottom-0 top-10! z-40 bg-black/40 backdrop-blur-[2px] dark:bg-black/60',
      content: 'z-50 max-w-md',
    }">
    <template #body>
      <div class="space-y-3 text-xs leading-relaxed text-muted">
        <p>
          请先阅读
          <button
            type="button"
            class="text-primary underline underline-offset-2"
            @click="openExternal(PROTOCOL_URL)">
            哔哩哔哩直播服务协议
          </button>
          ，同意后再进行开播。
        </p>
        <p>开播行为须遵守平台直播规范，请自行确认直播间内容合规。</p>
      </div>
    </template>

    <template #footer>
      <div class="flex w-full justify-end gap-2">
        <UButton
          color="neutral"
          variant="outline"
          size="sm"
          label="取消"
          @click="emit('cancel')" />
        <UButton
          size="sm"
          label="我已阅读并同意"
          icon="i-lucide-check"
          @click="emit('accept')" />
      </div>
    </template>
  </UModal>
</template>
