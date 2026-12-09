import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useToast } from "@nuxt/ui/composables";
import { useConfigStore } from "@/stores/config";

type RelayPhase =
  "stopped" | "starting" | "listening" | "detected" | "forwarding" | "error";

interface RelayStatus {
  state: RelayPhase;
  message: string;
  session: number;
  running: boolean;
}

interface RelayNotice {
  level: "info" | "warning" | "error";
  title: string;
  description: string;
}

export const useRelayStore = defineStore("relay", () => {
  const configStore = useConfigStore();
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

  let listenersReady = false;

  async function sync() {
    try {
      await invoke("relay_sync");
    } catch (error) {
      toast.add({
        title: "启动推流转发失败",
        description: error instanceof Error ? error.message : String(error),
        color: "error",
        icon: "i-lucide-circle-alert",
      });
    }
  }

  async function stop() {
    try {
      await invoke("relay_stop");
    } catch (error) {
      console.error("Failed to stop relay:", error);
    }
  }

  async function restart() {
    await sync();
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

    const unlistenNotice = await listen<RelayNotice>(
      "relay-notice",
      ({ payload }) => {
        toast.add({
          title: payload.title,
          description: payload.description,
          color:
            payload.level === "error"
              ? "error"
              : payload.level === "warning"
                ? "warning"
                : "info",
          icon:
            payload.level === "error"
              ? "i-lucide-circle-alert"
              : payload.level === "warning"
                ? "i-lucide-clock"
                : "i-lucide-square",
        });
      },
    );

    return () => {
      listenersReady = false;
      unlistenStatus();
      unlistenNotice();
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
    sync,
    stop,
    restart,
    initListeners,
  };
});
