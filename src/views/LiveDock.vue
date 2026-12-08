<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { emit, listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useToast } from "@nuxt/ui/composables";
import QrcodeVue from "qrcode.vue";
import AppRail from "@/components/AppRail.vue";
import LiveControl from "@/components/LiveControl.vue";
import DanmakuPanel from "@/components/DanmakuPanel.vue";
import StatusBar from "@/components/StatusBar.vue";
import StreamSettingsSlideover from "@/components/StreamSettingsSlideover.vue";
import SettingsSlideover from "@/components/SettingsSlideover.vue";
import AccountSlideover from "@/components/AccountSlideover.vue";
import ManagerSlideover from "@/components/ManagerSlideover.vue";
import { useConfigStore } from "@/stores/config";
import { useLiveStore } from "@/stores/live";
import { useRelayStore } from "@/stores/relay";
import { getRoomInfo } from "@/api/live";
import { useRequestContext } from "@/composables/useRequestContext";

type Panel = "account" | "manager" | "settings";

defineEmits<{
  logout: [];
}>();

const configStore = useConfigStore();
const liveStore = useLiveStore();
const relayStore = useRelayStore();
const toast = useToast();

const activePanel = ref<Panel | null>(null);
const streamSettingsOpen = ref(false);
const commentsDetached = ref(false);

function panelModel(panel: Panel) {
  return computed({
    get: () => activePanel.value === panel,
    set: (value: boolean) => {
      if (value) {
        activePanel.value = panel;
      } else if (activePanel.value === panel) {
        activePanel.value = null;
      }
    },
  });
}

const settingsOpen = panelModel("settings");
const accountOpen = panelModel("account");
const managerOpen = panelModel("manager");

let disposeListeners: Array<() => void> = [];
let disposed = false;
let statusTimer: ReturnType<typeof setInterval> | null = null;
let statusPolling = false;
let liveStateChangedAt = 0;
let relaySyncTimer: ReturnType<typeof setTimeout> | null = null;

async function getCommentsWindow() {
  return WebviewWindow.getByLabel("comments");
}

async function showCommentsWindow() {
  try {
    const window = await getCommentsWindow();
    if (!window) {
      toast.add({
        title: "找不到弹幕悬浮窗",
        color: "error",
        icon: "i-lucide-circle-alert",
      });
      return;
    }
    await window.show();
    await window.setFocus();
    await emit("comments-window-visibility", true);
    commentsDetached.value = true;
  } catch (error) {
    toast.add({
      title: "显示悬浮窗失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }
}

async function dockCommentsWindow() {
  try {
    await emit("comments-window-visibility", false);
    const window = await getCommentsWindow();
    await window?.hide();
    commentsDetached.value = false;
  } catch (error) {
    toast.add({
      title: "收回悬浮窗失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }
}

function openPanel(panel: Panel) {
  activePanel.value = activePanel.value === panel ? null : panel;
}

watch(
  () => [
    configStore.config.relayEnabled,
    configStore.config.relayPort,
    configStore.config.relayStreamKey,
  ],
  () => {
    if (relaySyncTimer) clearTimeout(relaySyncTimer);
    relaySyncTimer = setTimeout(() => {
      void relayStore.sync();
    }, 800);
  },
);

watch(
  () => configStore.config.isOpenLive,
  () => {
    liveStateChangedAt = Date.now();
  },
  { immediate: true },
);

async function pollLiveStatus() {
  if (statusPolling || liveStore.starting || liveStore.stopping) return;
  if (!configStore.config.roomId) return;
  if (Date.now() - liveStateChangedAt < 30_000) return;

  statusPolling = true;
  try {
    const info = await getRoomInfo(
      configStore.config.roomId,
      useRequestContext(),
    );
    const isLive = info.live_status === 1;
    if (isLive === configStore.config.isOpenLive) return;

    if (isLive) {
      configStore.updateConfig({
        isOpenLive: true,
        roomTitle:
          typeof info.title === "string"
            ? info.title
            : configStore.config.roomTitle,
        categoryId: info.parent_area_id
          ? String(info.parent_area_id)
          : configStore.config.categoryId,
        areaId: info.area_id ? String(info.area_id) : configStore.config.areaId,
      });
      toast.add({
        title: "检测到直播已开始",
        description: "直播状态已与哔哩哔哩同步",
        color: "success",
        icon: "i-lucide-radio",
      });
    } else {
      configStore.updateConfig({ isOpenLive: false, streams: [] });
      toast.add({
        title: "直播已结束",
        description: "直播状态已与哔哩哔哩同步",
        color: "info",
        icon: "i-lucide-square",
      });
    }
  } catch (error) {
    console.error("Failed to poll live status:", error);
  } finally {
    statusPolling = false;
  }
}

function retryStartStream() {
  liveStore.qrOpen = false;
  void liveStore.startStream();
}

function toggleCommentsWindow() {
  if (commentsDetached.value) {
    void dockCommentsWindow();
  } else {
    void showCommentsWindow();
  }
}

function revealMainWindow() {
  const window = getCurrentWindow();
  void window.show();
  void window.setFocus();
}

function toggleLive() {
  // Tray/shortcut actions may run while the main window is hidden. Bring it
  // back first so confirmation dialogs, QR codes and errors stay visible.
  revealMainWindow();

  if (configStore.config.isOpenLive) {
    liveStore.requestStopStream();
    return;
  }

  if (!liveStore.canStart) {
    toast.add({
      title: "无法开播",
      description: "请先在开播设置中填写标题与分区",
      color: "warning",
      icon: "i-lucide-clock",
    });
    return;
  }

  void liveStore.startStream();
}

onMounted(async () => {
  const disposers = await Promise.all([
    listen("comments-window-docked", () => {
      commentsDetached.value = false;
    }),
    listen("tray-toggle-comments", toggleCommentsWindow),
    listen("tray-toggle-live", toggleLive),
    listen("shortcut-toggle-comments", toggleCommentsWindow),
    listen("shortcut-toggle-live", toggleLive),
    relayStore.initListeners(),
  ]);

  if (disposed) {
    disposers.forEach((dispose) => dispose());
  } else {
    disposeListeners = disposers;
  }

  try {
    const window = await getCommentsWindow();
    if (window) {
      commentsDetached.value = await window.isVisible();
    }
  } catch (error) {
    console.error("Failed to query comments window visibility:", error);
  }

  if (disposed) return;

  statusTimer = setInterval(() => {
    void pollLiveStatus();
  }, 60_000);

  void relayStore.sync();
});

onUnmounted(() => {
  disposed = true;
  disposeListeners.forEach((dispose) => dispose());
  if (statusTimer) clearInterval(statusTimer);
  if (relaySyncTimer) clearTimeout(relaySyncTimer);
  void relayStore.stop();
});
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <div class="flex min-h-0 flex-1">
      <AppRail
        :active-panel="activePanel"
        :detached="commentsDetached"
        @dock="activePanel = null"
        @account="openPanel('account')"
        @manager="openPanel('manager')"
        @settings="openPanel('settings')"
        @show-floating="showCommentsWindow" />

      <main class="flex min-h-0 min-w-0 flex-1 flex-col">
        <LiveControl @open-settings="streamSettingsOpen = true" />
        <DanmakuPanel
          :detached="commentsDetached"
          @detach="showCommentsWindow"
          @show-floating="showCommentsWindow"
          @dock="dockCommentsWindow" />
      </main>
    </div>

    <StatusBar />

    <StreamSettingsSlideover v-model:open="streamSettingsOpen" />
    <SettingsSlideover v-model:open="settingsOpen" />
    <AccountSlideover v-model:open="accountOpen" @logout="$emit('logout')" />
    <ManagerSlideover v-model:open="managerOpen" />

    <UModal
      v-model:open="liveStore.qrOpen"
      title="开播验证"
      description="本次开播需要身份验证，请使用哔哩哔哩 App 扫码完成验证，然后点击「重新开播」。"
      :ui="{ content: 'max-w-xs' }">
      <template #body>
        <div class="flex justify-center">
          <div class="rounded-xl border border-default bg-white p-2">
            <QrcodeVue
              v-if="liveStore.qrUrl"
              :value="liveStore.qrUrl"
              :size="220"
              level="M"
              render-as="svg" />
          </div>
        </div>
      </template>
      <template #footer>
        <div class="flex w-full justify-end gap-2">
          <UButton
            color="neutral"
            variant="outline"
            size="sm"
            label="关闭"
            @click="liveStore.qrOpen = false" />
          <UButton
            size="sm"
            icon="i-lucide-refresh-cw"
            label="重新开播"
            :loading="liveStore.starting"
            @click="retryStartStream" />
        </div>
      </template>
    </UModal>

    <UModal
      v-model:open="liveStore.stopConfirmOpen"
      title="停止直播"
      description="停止后观众将无法继续观看当前直播。">
      <template #body>
        <p class="text-sm text-muted">确认要停止当前直播吗？</p>
      </template>
      <template #footer>
        <div class="flex w-full justify-end gap-2">
          <UButton
            color="neutral"
            variant="outline"
            size="sm"
            label="取消"
            :disabled="liveStore.stopping"
            @click="liveStore.stopConfirmOpen = false" />
          <UButton
            color="error"
            size="sm"
            icon="i-lucide-square"
            label="停止直播"
            :loading="liveStore.stopping"
            @click="liveStore.stopStream" />
        </div>
      </template>
    </UModal>
  </div>
</template>
