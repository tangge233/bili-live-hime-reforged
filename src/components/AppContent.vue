<script setup lang="ts">
import { onMounted, onUnmounted, ref, watchEffect } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useToast } from "@nuxt/ui/composables";
import { useConfigStore } from "@/stores/config";
import { useWsStore } from "@/stores/ws";
import { useLiveStore } from "@/stores/live";
import AppTitlebar from "@/components/AppTitlebar.vue";
import LoadingScreen from "@/screens/LoadingScreen.vue";
import LoginScreen from "@/screens/LoginScreen.vue";
import LiveDock from "@/views/LiveDock.vue";
import FloatingComments from "@/views/FloatingComments.vue";

type AuthState = "loading" | "login" | "authenticated";

const isCommentsWindow = (() => {
  try {
    return getCurrentWindow().label === "comments";
  } catch {
    return false;
  }
})();

const configStore = useConfigStore();
const wsStore = useWsStore();
const liveStore = useLiveStore();
const toast = useToast();

const authState = ref<AuthState>("loading");
const logoutConfirmOpen = ref(false);
const loggingOut = ref(false);
let disposeListeners: (() => void) | undefined;
let disposed = false;

onMounted(async () => {
  const dispose = await wsStore.initListeners();
  if (disposed) {
    dispose();
  } else {
    disposeListeners = dispose;
  }

  if (!configStore.isInitialized) {
    await configStore.init();
  }
});

onUnmounted(() => {
  disposed = true;
  disposeListeners?.();
});

watchEffect(() => {
  if (!configStore.isInitialized) return;

  const dark = configStore.config.theme === "dark";
  document.documentElement.classList.toggle("dark", dark);
  document.documentElement.style.colorScheme = dark ? "dark" : "light";
});

async function autoConnectDanmaku() {
  if (!configStore.config.danmakuAutoConnectOnStart) return;
  if (wsStore.connected || wsStore.connecting) return;

  const { uid, roomId, roomToken } = configStore.config;
  if (!uid || !roomId || !roomToken) return;

  await wsStore.connect(uid, roomId, roomToken);
}

function handleValidationComplete(isValid: boolean) {
  authState.value = isValid ? "authenticated" : "login";
  if (isValid) void autoConnectDanmaku();
}

function handleLoginSuccess() {
  authState.value = "loading";
}

function requestLogout() {
  if (loggingOut.value) return;

  if (configStore.config.isOpenLive) {
    logoutConfirmOpen.value = true;
    return;
  }
  void performLogout();
}

async function performLogout() {
  if (loggingOut.value) return;

  loggingOut.value = true;
  try {
    if (configStore.config.isOpenLive) {
      await liveStore.stopStream();
      // stopStream reports its own error and leaves isOpenLive untouched. Do
      // not discard the credentials if the stream is still running.
      if (configStore.config.isOpenLive) return;
    }

    await configStore.clearAuth();
    authState.value = "login";
    logoutConfirmOpen.value = false;
  } catch (error) {
    console.error("Failed to clear authentication:", error);
    toast.add({
      title: "退出登录失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  } finally {
    loggingOut.value = false;
  }
}
</script>

<template>
  <div v-if="isCommentsWindow" class="h-full">
    <FloatingComments v-if="configStore.isInitialized" />
    <div
      v-else
      class="flex h-full items-center justify-center bg-transparent text-xs text-white/60">
      正在载入弹幕...
    </div>
  </div>

  <div
    v-else
    class="flex h-full min-h-0 flex-col overflow-hidden border border-default bg-default text-default shadow-2xl">
    <AppTitlebar />

    <div
      v-if="!configStore.isInitialized"
      class="flex flex-1 items-center justify-center gap-2 text-sm text-muted">
      <UIcon
        name="i-lucide-loader-circle"
        class="size-4 animate-spin text-primary" />
      初始化中...
    </div>

    <LoadingScreen
      v-else-if="authState === 'loading'"
      @validation-complete="handleValidationComplete" />

    <LoginScreen
      v-else-if="authState === 'login'"
      @login-success="handleLoginSuccess" />

    <LiveDock v-else @logout="requestLogout" />

    <UModal
      v-model:open="logoutConfirmOpen"
      title="直播仍在进行"
      description="退出登录前需要先停止当前直播。">
      <template #body>
        <p class="text-sm text-muted">退出登录会先停止当前直播，是否继续？</p>
      </template>
      <template #footer>
        <div class="flex w-full justify-end gap-2">
          <UButton
            color="neutral"
            variant="outline"
            size="sm"
            label="取消"
            :disabled="loggingOut"
            @click="logoutConfirmOpen = false" />
          <UButton
            color="error"
            size="sm"
            icon="i-lucide-square"
            label="停止直播并退出"
            :loading="loggingOut"
            @click="performLogout" />
        </div>
      </template>
    </UModal>
  </div>
</template>
