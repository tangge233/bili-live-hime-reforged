import { onUnmounted, ref, watch, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { ContributionRankItem } from "@/types/rank";

const REFRESH_INTERVAL = 5000;

export function useContributionRank(enabled: Ref<boolean>) {
  const items = ref<ContributionRankItem[]>([]);
  const loading = ref(false);
  const error = ref<string | null>(null);

  let timer: ReturnType<typeof setInterval> | null = null;
  let requestId = 0;

  const stopTimer = () => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
  };

  async function isWindowVisible(): Promise<boolean> {
    if (document.visibilityState === "hidden") return false;
    try {
      return await getCurrentWindow().isVisible();
    } catch {
      return true;
    }
  }

  async function refresh() {
    if (!(await isWindowVisible())) return;

    const currentRequest = ++requestId;
    loading.value = true;
    error.value = null;

    try {
      const data = await invoke<ContributionRankItem[]>(
        "manager_contribution_rank",
      );
      if (currentRequest === requestId) {
        items.value = data;
      }
    } catch (cause) {
      if (currentRequest === requestId) {
        error.value = cause instanceof Error ? cause.message : "在线榜加载失败";
      }
    } finally {
      if (currentRequest === requestId) {
        loading.value = false;
      }
    }
  }

  watch(
    enabled,
    (isEnabled) => {
      stopTimer();
      if (isEnabled) {
        void refresh();
        timer = setInterval(() => void refresh(), REFRESH_INTERVAL);
      }
    },
    { immediate: true },
  );

  const handleVisibilityChange = () => {
    if (enabled.value && document.visibilityState === "visible") {
      void refresh();
    }
  };
  document.addEventListener("visibilitychange", handleVisibilityChange);

  onUnmounted(() => {
    requestId += 1;
    stopTimer();
    document.removeEventListener("visibilitychange", handleVisibilityChange);
  });

  return { items, loading, error, refresh };
}
