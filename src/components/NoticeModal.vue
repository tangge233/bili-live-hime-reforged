<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  accept: [];
}>();

const RATE_LIMIT_URL =
  "https://www.bilibili.com/blackboard/activity-pSrb2KQb6G.html";
const OPEN_PLATFORM_URL =
  "https://open.bilibili.com/doc/4/2e018d85-a96e-9deb-dcd6-478fb06cb5b2";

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
    :modal="false"
    title="使用须知"
    description="首次使用前请阅读以下内容"
    :ui="{
      overlay:
        'fixed inset-x-0 bottom-0 top-10! bg-black/40 backdrop-blur-[2px] dark:bg-black/60',
      content: 'max-w-md',
    }">
    <template #body>
      <div class="space-y-3 text-xs leading-relaxed text-muted">
        <p>
          原则上获取推流码需满足粉丝数≥5000人条件（见
          <button
            type="button"
            class="text-primary underline underline-offset-2"
            @click="openExternal(RATE_LIMIT_URL)">
            受限原因
          </button>
          ），但部分平台客观情况无法在 B 站开播（Linux 无官方客户端）。
        </p>
        <p>
          本软件仅适用于在官方生态受限的平台使用，并需要严格遵守 B
          站官方直播规范，并且自行承担可能的封禁风险。
        </p>
        <p>
          如果您有专业开播接入需求，请使用
          <button
            type="button"
            class="text-primary underline underline-offset-2"
            @click="openExternal(OPEN_PLATFORM_URL)">
            官方开放平台实现
          </button>
          。
        </p>
      </div>
    </template>

    <template #footer>
      <UButton
        block
        label="我已了解并继续"
        icon="i-lucide-check"
        @click="emit('accept')" />
    </template>
  </UModal>
</template>
