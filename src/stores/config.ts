import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  type AppConfig,
  type ConfigPatch,
  DEFAULT_CONFIG,
} from "@/types/config";
import { useWsStore } from "@/stores/ws";

/**
 * Thin mirror of the config owned by Rust. Business state (session, live
 * status, streams, cookies) is only changed through Rust commands; this store
 * keeps rendering in sync and forwards user edits.
 */
export const useConfigStore = defineStore("config", () => {
  const config = ref<AppConfig>({ ...DEFAULT_CONFIG });
  const isInitialized = ref(false);

  let pendingInit: Promise<void> | null = null;
  let configRequestId = 0;

  async function init() {
    if (pendingInit) return pendingInit;

    pendingInit = (async () => {
      const requestId = ++configRequestId;
      const next = await invoke<AppConfig>("config_get");
      if (requestId === configRequestId) config.value = next;

      await listen<AppConfig>("config-changed", (event) => {
        // A broadcast is authoritative and invalidates older command replies.
        configRequestId += 1;
        config.value = event.payload;
      });

      isInitialized.value = true;
    })().finally(() => {
      pendingInit = null;
    });

    return pendingInit;
  }

  async function refresh() {
    const requestId = ++configRequestId;
    const next = await invoke<AppConfig>("config_get");
    if (requestId === configRequestId) config.value = next;
  }

  function replace(next: AppConfig) {
    configRequestId += 1;
    config.value = next;
  }

  async function updateConfig(patch: ConfigPatch): Promise<boolean> {
    // Optimistic update keeps inputs responsive; the command result is
    // authoritative and an event from Rust will overwrite this mirror.
    config.value = { ...config.value, ...patch };
    const requestId = ++configRequestId;

    try {
      const next = await invoke<AppConfig>("config_update", { patch });
      if (requestId === configRequestId) config.value = next;
      return true;
    } catch (error) {
      console.error("保存配置失败:", error);
      if (requestId === configRequestId) {
        await refresh().catch(() => undefined);
      }
      return false;
    }
  }

  async function clearAuth() {
    const ws = useWsStore();
    try {
      await invoke<AppConfig>("auth_logout");
    } finally {
      ws.reset();
    }
  }

  return {
    config,
    isInitialized,
    init,
    refresh,
    replace,
    updateConfig,
    clearAuth,
  };
});
