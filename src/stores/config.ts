import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { type AppConfig, DEFAULT_CONFIG, type AppCookie } from "@/types/config";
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
  let disposeListener: (() => void) | null = null;

  async function init() {
    if (pendingInit) return pendingInit;

    pendingInit = (async () => {
      config.value = await invoke<AppConfig>("config_get");

      const stop = await listen<AppConfig>("config-changed", (event) => {
        config.value = event.payload;
      });
      disposeListener = stop;

      isInitialized.value = true;
    })().finally(() => {
      pendingInit = null;
    });

    return pendingInit;
  }

  async function refresh() {
    config.value = await invoke<AppConfig>("config_get");
  }

  function replace(next: AppConfig) {
    config.value = next;
  }

  function updateConfig(patch: Partial<AppConfig>) {
    // Optimistic update keeps inputs responsive; the command result is
    // authoritative and an event from Rust will overwrite this mirror.
    config.value = { ...config.value, ...patch };

    void invoke<AppConfig>("config_update", { patch })
      .then((next) => {
        config.value = next;
      })
      .catch(async (error) => {
        console.error("保存配置失败:", error);
        await refresh().catch(() => undefined);
      });
  }

  function setCookies(cookies: AppCookie[]) {
    updateConfig({ cookies });
  }

  async function clearAuth() {
    const ws = useWsStore();
    try {
      await invoke<AppConfig>("auth_logout");
    } finally {
      ws.reset();
    }
  }

  function getCookieString(): string {
    const cookies = config.value.cookies;
    if (!cookies || cookies.length === 0) return "";
    return cookies.map((cookie) => `${cookie.name}=${cookie.value}`).join("; ");
  }

  function getCookie(name: string): string | null {
    const cookie = config.value.cookies.find((item) => item.name === name);
    return cookie ? cookie.value : null;
  }

  function dispose() {
    disposeListener?.();
    disposeListener = null;
  }

  return {
    config,
    isInitialized,
    init,
    refresh,
    replace,
    updateConfig,
    setCookies,
    clearAuth,
    getCookieString,
    getCookie,
    dispose,
  };
});
