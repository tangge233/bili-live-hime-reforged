import { ref, type Ref } from "vue";

export type AsyncListStatus = "loading" | "error" | "empty" | "success";

interface UseAsyncListReturn<T> {
  items: Ref<T[]>;
  status: Ref<AsyncListStatus>;
  load: () => Promise<void>;
}

/**
 * Shared loading/error/empty/success state machine for the room-management
 * lists. Callers supply a loader that fetches every page and returns the
 * flattened items.
 */
export function useAsyncList<T>(
  fetcher: () => Promise<T[]>,
  onError?: (error: unknown) => void,
): UseAsyncListReturn<T> {
  const items = ref<T[]>([]) as Ref<T[]>;
  const status = ref<AsyncListStatus>("loading");

  async function load() {
    status.value = "loading";
    try {
      const result = await fetcher();
      items.value = result;
      status.value = result.length > 0 ? "success" : "empty";
    } catch (error) {
      status.value = "error";
      onError?.(error);
    }
  }

  return { items, status, load };
}

