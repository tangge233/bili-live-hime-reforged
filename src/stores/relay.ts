import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useToast } from "@nuxt/ui/composables";
import { useConfigStore } from "@/stores/config";
import { useLiveStore } from "@/stores/live";
import { fullStreamUrl } from "@/lib/stream";
import type { Stream } from "@/types/config";

type RelayPhase =
  "stopped" | "starting" | "listening" | "detected" | "forwarding" | "error";

interface RelayStatus {
  state: RelayPhase;
  message: string;
  session: number;
  running: boolean;
}

interface RelayStreamEvent {
  event: "started" | "ended";
  reason: "obs" | "relay" | "error";
  session: number;
}

export const useRelayStore = defineStore("relay", () => {
  const configStore = useConfigStore();
  const liveStore = useLiveStore();
  const toast = useToast();

  const phase = ref<RelayPhase>("stopped");
  const message = ref("");
  const running = ref(false);

  const enabled = computed(() => configStore.config.relayEnabled);
  const obsServer = computed(
    () => `rtmp://127.0.0.1:${configStore.config.relayPort}/live`,
  );
  const phaseDotClass = computed(() => {
    switch (phase.value) {
      case "listening":
      case "detected":
      case "forwarding":
        return "bg-success";
      case "starting":
        return "bg-warning";
      case "error":
        return "bg-error";
      default:
        return "bg-dimmed";
    }
  });
  const phaseText = computed(() => {
    switch (phase.value) {
      case "starting":
        return "正在启动";
      case "listening":
        return "等待 OBS 推流";
      case "detected":
        return "检测到推流，准备开播";
      case "forwarding":
        return "正在转发";
      case "error":
        return "转发异常";
      default:
        return "未运行";
    }
  });

  let startedByRelay = false;
  let handledSession = 0;
  let autoStopTimer: ReturnType<typeof setTimeout> | null = null;
  let listenersReady = false;
  let starting: Promise<void> | null = null;

  function clearAutoStop() {
    if (autoStopTimer) {
      clearTimeout(autoStopTimer);
      autoStopTimer = null;
    }
  }

  function showError(title: string, error: unknown) {
    toast.add({
      title,
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }

  watch(
    () => configStore.config.isOpenLive,
    (isLive) => {
      if (!isLive) startedByRelay = false;
    },
  );

  async function start() {
    if (starting) return starting;
    if (running.value) return;

    // A fresh Rust runner numbers its sessions from 1 again, so an old
    // high-water mark must not discard the new run's first event.
    handledSession = 0;

    phase.value = "starting";
    message.value = "";

    starting = (async () => {
      try {
        await invoke("relay_start", {
          port: configStore.config.relayPort,
          key: configStore.config.relayStreamKey,
        });
        running.value = true;
      } catch (error) {
        running.value = false;
        phase.value = "error";
        message.value = error instanceof Error ? error.message : String(error);
        showError("启动推流转发失败", error);
      } finally {
        starting = null;
      }
    })();

    return starting;
  }

  async function stop() {
    clearAutoStop();

    // A start may still be in flight; wait for it so the stop command cannot
    // be overtaken by the start command and leave the UI reporting a relay
    // that the backend already shut down.
    const pendingStart = starting;
    if (pendingStart) await pendingStart;
    starting = null;

    running.value = false;
    phase.value = "stopped";
    message.value = "";

    try {
      await invoke("relay_stop");
    } catch (error) {
      console.error("Failed to stop relay:", error);
    }
  }

  async function restart() {
    await stop();
    await start();
  }

  async function sync() {
    if (!configStore.config.relayEnabled) {
      await stop();
      return;
    }

    if (running.value) {
      await restart();
    } else {
      await start();
    }
  }

  async function abort(targetSession: number) {
    try {
      await invoke("relay_abort", { session: targetSession });
    } catch (error) {
      console.error("Failed to abort relay session:", error);
    }
  }

  async function setTarget(
    targetSession: number,
    stream: Stream,
  ): Promise<boolean> {
    try {
      await invoke("relay_set_target", {
        session: targetSession,
        url: fullStreamUrl(stream),
      });
      return true;
    } catch (error) {
      showError("设置转发地址失败", error);
      await abort(targetSession);
      return false;
    }
  }

  async function handleStreamStarted(targetSession: number) {
    if (targetSession <= handledSession) return;
    handledSession = targetSession;
    clearAutoStop();

    const config = configStore.config;

    if (liveStore.starting || liveStore.stopping) {
      toast.add({
        title: "暂无法自动开播",
        description: "直播状态正在切换，请稍后重新推流",
        color: "warning",
        icon: "i-lucide-clock",
      });
      await abort(targetSession);
      return;
    }

    if (!config.relayAutoStartLive) {
      const stream = liveStore.activeStream;
      if (stream) {
        await setTarget(targetSession, stream);
        return;
      }

      toast.add({
        title: "检测到 OBS 推流",
        description: "自动开播已关闭，请先手动开始直播",
        color: "warning",
        icon: "i-lucide-radio",
      });
      await abort(targetSession);
      return;
    }

    if (config.isOpenLive && liveStore.activeStream) {
      const ok = await setTarget(targetSession, liveStore.activeStream);
      if (!ok && startedByRelay) {
        startedByRelay = false;
        await liveStore.stopStream();
      }
      return;
    }

    if (config.isOpenLive) {
      toast.add({
        title: "检测到 OBS 推流",
        description: "当前直播没有可用推流地址，请重新开播",
        color: "error",
        icon: "i-lucide-circle-alert",
      });
      await abort(targetSession);
      return;
    }

    const stream = await liveStore.startStream();
    if (!stream) {
      toast.add({
        title: "自动开播失败",
        description: "请检查标题与分区，或完成扫码验证后重新推流",
        color: "error",
        icon: "i-lucide-circle-alert",
      });
      await abort(targetSession);
      return;
    }

    startedByRelay = true;
    const ok = await setTarget(targetSession, stream);
    if (!ok) {
      startedByRelay = false;
      await liveStore.stopStream();
    }
  }

  function handleStreamEnded(targetSession: number, reason: string) {
    if (targetSession !== handledSession) return;
    if (reason !== "obs" && reason !== "error") return;
    if (!configStore.config.relayAutoStopLive || !startedByRelay) return;

    clearAutoStop();
    autoStopTimer = setTimeout(() => {
      autoStopTimer = null;
      void (async () => {
        if (!configStore.config.isOpenLive) {
          startedByRelay = false;
          return;
        }

        startedByRelay = false;
        await liveStore.stopStream();
        if (configStore.config.isOpenLive) {
          toast.add({
            title: "自动下播失败",
            description: "请检查网络后手动停止直播",
            color: "error",
            icon: "i-lucide-circle-alert",
          });
          return;
        }

        toast.add({
          title: "OBS 推流已结束",
          description: "已自动关闭直播",
          color: "info",
          icon: "i-lucide-square",
        });
      })();
    }, 8000);
  }

  async function initListeners(): Promise<() => void> {
    if (listenersReady) return () => {};
    listenersReady = true;

    const unlistenStatus = await listen<RelayStatus>(
      "relay-status",
      ({ payload }) => {
        phase.value = payload.state;
        message.value = payload.message;
        running.value = payload.running;
      },
    );

    const unlistenStream = await listen<RelayStreamEvent>(
      "relay-stream",
      ({ payload }) => {
        if (payload.event === "started") {
          void handleStreamStarted(payload.session);
        } else {
          handleStreamEnded(payload.session, payload.reason);
        }
      },
    );

    return () => {
      listenersReady = false;
      unlistenStatus();
      unlistenStream();
    };
  }

  return {
    phase,
    message,
    running,
    enabled,
    obsServer,
    phaseText,
    phaseDotClass,
    start,
    stop,
    restart,
    sync,
    setTarget,
    abort,
    initListeners,
  };
});
