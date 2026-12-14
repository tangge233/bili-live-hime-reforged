<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

const emit = defineEmits<{
  "validation-complete": [isValid: boolean];
}>();

const status = ref("正在验证登录状态...");
const retryAvailable = ref(false);
let validating = false;
let cancelled = false;

function parseBootstrapError(error: unknown): {
  message: string;
  authInvalid: boolean;
} {
  if (error && typeof error === "object") {
    const payload = error as Record<string, unknown>;
    return {
      message:
        typeof payload.message === "string" ? payload.message : String(error),
      authInvalid: payload.authInvalid === true,
    };
  }
  return {
    message: error instanceof Error ? error.message : String(error),
    authInvalid: false,
  };
}

async function validateSession() {
  if (validating || cancelled) return;
  validating = true;
  retryAvailable.value = false;
  status.value = "正在验证登录状态...";

  try {
    status.value = "正在同步账号与直播间...";
    await invoke("bootstrap");
    if (cancelled) return;

    status.value = "验证成功！";
    emit("validation-complete", true);
  } catch (error) {
    if (cancelled) return;
    const failure = parseBootstrapError(error);
    status.value = "初始化错误：" + failure.message;
    if (failure.authInvalid) {
      await new Promise((resolve) => setTimeout(resolve, 1000));
      if (!cancelled) {
        emit("validation-complete", false);
      }
    } else {
      retryAvailable.value = true;
    }
  } finally {
    validating = false;
  }
}

function retry() {
  void validateSession();
}

function switchAccount() {
  emit("validation-complete", false);
}

onMounted(() => {
  void validateSession();
});

onUnmounted(() => {
  cancelled = true;
});
</script>

<template>
  <div class="flex min-h-0 flex-1 items-center justify-center p-6">
    <div class="w-full max-w-xs space-y-5 text-center">
      <div
        class="mx-auto grid size-14 place-items-center rounded-2xl bg-primary/10 text-primary">
        <UIcon name="i-simple-icons:bilibili" class="size-7" />
      </div>

      <div class="space-y-1">
        <h1 class="text-base font-semibold text-highlighted">
          哔哩哔哩直播姬（仮）
        </h1>
        <p class="text-xs text-muted">正在准备直播控制台</p>
      </div>

      <div class="flex items-center justify-center gap-2 text-xs text-muted">
        <UIcon
          :name="
            retryAvailable
              ? 'i-lucide-circle-alert'
              : 'i-lucide-loader-circle'
          "
          class="size-4"
          :class="retryAvailable ? 'text-error' : 'animate-spin text-primary'" />
        <span>{{ status }}</span>
      </div>

      <div v-if="retryAvailable" class="flex justify-center gap-2">
        <UButton
          size="xs"
          icon="i-lucide-refresh-cw"
          label="重试"
          @click="retry" />
        <UButton
          size="xs"
          color="neutral"
          variant="outline"
          label="重新登录"
          @click="switchAccount" />
      </div>
    </div>
  </div>
</template>
