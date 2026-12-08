import { useConfigStore } from "@/stores/config";
import type { AppCookie } from "@/types/config";
import type { RequestContext } from "@/lib/api";

/**
 * Bridges the config store to the transport layer. API modules take a plain
 * `RequestContext`, so this is the only place that knows the session lives in
 * the store.
 */
export function useRequestContext(): RequestContext {
  const configStore = useConfigStore();

  return {
    cookie: configStore.getCookieString(),
    onSessionCookies: (cookies: AppCookie[]) => {
      if (cookies.length === 0) return;

      const merged = new Map(
        configStore.config.cookies.map((cookie) => [cookie.name, cookie.value]),
      );
      for (const cookie of cookies) {
        merged.set(cookie.name, cookie.value);
      }

      configStore.setCookies(
        [...merged].map(([name, value]) => ({ name, value })),
      );
    },
  };
}

export interface RoomAuth {
  roomId: number;
  csrf: string;
}

/** Room id plus CSRF token, read from the store at call time. */
export function useRoomAuth(): RoomAuth {
  const configStore = useConfigStore();
  return {
    roomId: configStore.config.roomId,
    csrf: configStore.getCookie("bili_jct") || "",
  };
}

export interface WbiKeys {
  imgKey: string;
  subKey: string;
}

export function useWbiKeys(): WbiKeys {
  const config = useConfigStore().config;
  return { imgKey: config.img_url, subKey: config.sub_url };
}
