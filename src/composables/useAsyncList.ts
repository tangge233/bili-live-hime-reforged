import { ref, type Ref } from "vue";

export type AsyncListStatus = "loading" | "error" | "empty" | "success";

/**
 * Upper bound on how many pages are fetched for a list. `total_page` comes
 * from the server, so an unexpected value must not turn into hundreds of
 * parallel requests.
 */
export const MAX_LIST_PAGES = 20;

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

/**
 * Fetches page 1 to learn the page count, then loads the remaining pages in
 * parallel up to `MAX_LIST_PAGES`.
 */
export async function fetchAllPages<T>(
  fetchPage: (page: number) => Promise<{ items: T[]; totalPages: number }>,
): Promise<T[]> {
  const first = await fetchPage(1);
  const totalPages = Math.min(Math.max(first.totalPages, 1), MAX_LIST_PAGES);

  if (totalPages <= 1) return first.items;

  const remaining = await Promise.all(
    Array.from({ length: totalPages - 1 }, (_, index) => fetchPage(index + 2)),
  );

  return [...first.items, ...remaining.flatMap((page) => page.items)];
}
