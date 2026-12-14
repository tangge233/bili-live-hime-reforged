import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useToast } from "@nuxt/ui/composables";
import { useConfigStore } from "@/stores/config";
import type { AppConfig, Stream } from "@/types/config";

interface LiveStateEvent {
  starting: boolean;
  stopping: boolean;
}

interface LiveStatusEvent {
  isLive: boolean;
}

interface LiveStartResult {
  status: "started" | "verificationRequired" | "faceAuthRequired";
  qrUrl?: string;
  config: AppConfig;
}

export const useLiveStore = defineStore("live", () => {
  const configStore = useConfigStore();
  const toast = useToast();

  const starting = ref(false);
  const stopping = ref(false);
  const stopConfirmOpen = ref(false);
  const qrOpen = ref(false);
  const qrUrl = ref("");
  const liveProtocolOpen = ref(false);

  let listenersReady = false;

  const canStart = computed(() => {
    const config = configStore.config;
    return (
      !config.isOpenLive &&
      config.roomTitle.trim() !== "" &&
      config.categoryId !== "" &&
      config.areaId !== ""
    );
  });

  const activeStream = computed<Stream | undefined>(
    () => configStore.config.streams[0],
  );

  function showError(error: unknown) {
    const message = error instanceof Error ? error.message : String(error);
    toast.add({
      title: "操作失败",
      description: message,
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }

  async function startStream(): Promise<Stream | undefined> {
    if (!canStart.value || starting.value) return undefined;

    // All entry points (buttons, tray, shortcuts, relay) funnel through here.
    if (!configStore.config.liveProtocolAgreed) {
      liveProtocolOpen.value = true;
      return undefined;
    }

    starting.value = true;
    try {
      const result = await invoke<LiveStartResult>("live_start");
      configStore.replace(result.config);

      if (result.status !== "started") {
        qrUrl.value = result.qrUrl ?? "";
        qrOpen.value = true;
        return undefined;
      }

      qrOpen.value = false;
      qrUrl.value = "";
      toast.add({
        title: "直播已开始",
        description: "推流地址和密钥已准备好",
        color: "success",
        icon: "i-lucide-radio",
      });
      return result.config.streams[0];
    } catch (error) {
      showError(error);
      return undefined;
    } finally {
      starting.value = false;
    }
  }

  async function acceptLiveProtocol() {
    const saved = await configStore.updateConfig({ liveProtocolAgreed: true });
    if (!saved) return;

    liveProtocolOpen.value = false;
    await startStream();
  }

  function cancelLiveProtocol() {
    liveProtocolOpen.value = false;
  }

  function requestStopStream() {
    if (!configStore.config.isOpenLive || stopping.value) return;
    stopConfirmOpen.value = true;
  }

  async function stopStream() {
    if (stopping.value) return;

    stopping.value = true;
    try {
      const config = await invoke<AppConfig>("live_stop");
      configStore.replace(config);
      toast.add({
        title: "直播已停止",
        color: "success",
        icon: "i-lucide-square",
      });
    } catch (error) {
      showError(error);
    } finally {
      stopping.value = false;
      stopConfirmOpen.value = false;
    }
  }

  async function saveTitle(title: string) {
    if (title.trim() === "") return;
    const config = await invoke<AppConfig>("live_update_title", { title });
    configStore.replace(config);
    toast.add({
      title: "标题已更新",
      color: "success",
      icon: "i-lucide-check",
    });
  }

  async function saveArea() {
    if (configStore.config.areaId === "") return;
    const config = await invoke<AppConfig>("live_update_area", {
      areaId: configStore.config.areaId,
    });
    configStore.replace(config);
    toast.add({
      title: "分区已更新",
      color: "success",
      icon: "i-lucide-check",
    });
  }

  async function copy(text: string, label = "已复制") {
    try {
      await navigator.clipboard.writeText(text);
      toast.add({
        title: label,
        color: "success",
        icon: "i-lucide-copy-check",
      });
    } catch (error) {
      showError(error);
    }
  }

  async function initListeners(): Promise<() => void> {
    if (listenersReady) return () => {};
    listenersReady = true;

    const unlistenState = await listen<LiveStateEvent>(
      "live-state-changed",
      ({ payload }) => {
        starting.value = payload.starting;
        stopping.value = payload.stopping;
      },
    );

    const unlistenStatus = await listen<LiveStatusEvent>(
      "live-status-changed",
      ({ payload }) => {
        toast.add({
          title: payload.isLive ? "检测到直播已开始" : "直播已结束",
          description: "直播状态已与哔哩哔哩同步",
          color: payload.isLive ? "success" : "info",
          icon: payload.isLive ? "i-lucide-radio" : "i-lucide-square",
        });
      },
    );

    return () => {
      listenersReady = false;
      unlistenState();
      unlistenStatus();
    };
  }

  return {
    starting,
    stopping,
    stopConfirmOpen,
    qrOpen,
    qrUrl,
    liveProtocolOpen,
    canStart,
    activeStream,
    startStream,
    acceptLiveProtocol,
    cancelLiveProtocol,
    requestStopStream,
    stopStream,
    saveTitle,
    saveArea,
    copy,
    initListeners,
  };
});
