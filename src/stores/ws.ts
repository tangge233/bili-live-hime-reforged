import { defineStore } from "pinia";
import { ref } from "vue";
import { type Comment } from "@/types/comment";
import { invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { useToast } from "@nuxt/ui/composables";

interface ConnectionEvent {
  status: string;
}

interface ErrorEvent {
  error: string;
}

type CommentKind = "chat" | "enter" | "gift" | "superchat";

/** Normalized message emitted by the Rust danmaku parser. */
interface CommentEvent {
  kind: CommentKind;
  uid?: number;
  username: string;
  avatar: string;
  message: string;
  /** Unix timestamp in milliseconds. */
  timestamp: number;
  giftName?: string;
  giftCount?: number;
  amount?: number;
}

type DanmakuEvent =
  | { type: "comment"; comment: CommentEvent }
  | { type: "watched"; watched: number }
  | { type: "online"; online: number }
  | { type: "guardBuy"; username: string; guardLevel: number };

const MAX_REGULAR_MESSAGES = 500;
const MAX_SUPER_CHATS = 200;
// Coalesce bursts so Vue and the chat list update at most ~20 times per second.
const MESSAGE_BATCH_INTERVAL = 50;

let nextMessageId = 0;

function createMessageId(): string {
  nextMessageId += 1;
  return `${Date.now().toString(36)}-${nextMessageId.toString(36)}`;
}

function guardName(level: number): string {
  switch (level) {
    case 1:
      return "总督";
    case 2:
      return "提督";
    case 3:
      return "舰长";
    default:
      return "大航海";
  }
}

function appendBounded<T>(items: T[], item: T, limit: number): T[] {
  if (items.length >= limit) {
    return [...items.slice(items.length - limit + 1), item];
  }
  return [...items, item];
}

function toComment(event: CommentEvent): Comment {
  return {
    id: createMessageId(),
    uid: event.uid,
    username: event.username,
    avatar: event.avatar,
    message: event.message,
    timestamp: new Date(event.timestamp),
    type: event.kind,
    giftName: event.giftName,
    giftCount: event.giftCount,
    amount: event.amount,
  };
}

export const useWsStore = defineStore("ws", () => {
  const connected = ref(false);
  const connecting = ref(false);
  const regularMessages = ref<Comment[]>([]);
  const superChats = ref<Comment[]>([]);
  const watchedUser = ref(0);
  const onlineCount = ref(0);

  const toast = useToast();
  let pendingMessages: Comment[] = [];
  let flushTimer: ReturnType<typeof setTimeout> | null = null;

  function flushRegularMessages() {
    flushTimer = null;
    if (pendingMessages.length === 0) return;

    const incoming = pendingMessages;
    pendingMessages = [];
    const merged = regularMessages.value.concat(incoming);
    regularMessages.value =
      merged.length > MAX_REGULAR_MESSAGES
        ? merged.slice(merged.length - MAX_REGULAR_MESSAGES)
        : merged;
  }

  function pushRegular(comment: Comment) {
    pendingMessages.push(comment);
    if (flushTimer === null) {
      flushTimer = setTimeout(flushRegularMessages, MESSAGE_BATCH_INTERVAL);
    }
  }

  function pushSuperChat(comment: Comment) {
    superChats.value = appendBounded(
      superChats.value,
      comment,
      MAX_SUPER_CHATS,
    );
  }

  function resetMessages() {
    if (flushTimer !== null) {
      clearTimeout(flushTimer);
      flushTimer = null;
    }
    pendingMessages = [];
    regularMessages.value = [];
    superChats.value = [];
  }

  function clearMessages() {
    resetMessages();
    // Both the main and floating windows keep their own message lists. Tell
    // the other window to clear its copy as well.
    void emit("messages-cleared").catch((error) => {
      console.error("Failed to broadcast message clear:", error);
    });
  }

  function reset() {
    connected.value = false;
    connecting.value = false;
    resetMessages();
    watchedUser.value = 0;
    onlineCount.value = 0;
  }

  async function connect(uid: number, room: number, token: string) {
    connecting.value = true;
    try {
      await invoke("comment_connect", { uid, room, token });
    } catch (error) {
      const message = String(error);
      if (!message.includes("Already connected")) {
        toast.add({
          title: "连接弹幕失败",
          description: message,
          color: "error",
          icon: "i-lucide-circle-alert",
        });
      }

      try {
        connected.value = await invoke<boolean>("comment_is_connected");
      } catch {
        connected.value = false;
      }
      connecting.value = false;
    }
  }

  async function disconnect() {
    connecting.value = true;
    try {
      await invoke("comment_disconnect");
      connected.value = false;
      connecting.value = false;
    } catch (error) {
      toast.add({
        title: "断开弹幕失败",
        description: String(error),
        color: "error",
        icon: "i-lucide-circle-alert",
      });
      connecting.value = false;
    }
  }

  async function initListeners(): Promise<() => void> {
    try {
      const isConnected = await invoke<boolean>("comment_is_connected");
      connected.value = isConnected;
      connecting.value = false;
    } catch (error) {
      console.error("Failed to query comment connection status:", error);
      connected.value = false;
      connecting.value = false;
    }

    const unlistenSuccess = await listen<ConnectionEvent>(
      "connection-success",
      (event) => {
        console.log("Connected:", event.payload);
        connected.value = true;
        connecting.value = false;
      },
    );

    const unlistenClosed = await listen<ConnectionEvent>(
      "connection-closed",
      (event) => {
        console.log("Disconnected:", event.payload);
        connected.value = false;
        connecting.value = false;
      },
    );

    // The Rust side owns the Bilibili protocol: JSON parsing, command
    // dispatch, protobuf decoding and field normalization all happen there.
    // This listener only routes already-normalized events into the UI state.
    const unlistenConnecting = await listen<ConnectionEvent>(
      "connection-connecting",
      () => {
        connecting.value = true;
      },
    );

    const unlistenMessage = await listen<DanmakuEvent>(
      "danmaku-event",
      (event) => {
        const payload = event.payload;

        switch (payload.type) {
          case "comment": {
            const data = payload.comment;
            const comment = toComment(data);

            if (data.kind === "superchat") {
              pushSuperChat(comment);
              toast.add({
                title: `醒目留言 ¥${data.amount ?? 0}`,
                description: `${data.username}：${data.message}`,
                color: "warning",
                icon: "i-lucide-sparkles",
                duration: 6000,
              });
            } else {
              pushRegular(comment);
            }
            break;
          }
          case "watched":
            watchedUser.value = payload.watched;
            break;
          case "online":
            onlineCount.value = payload.online;
            break;
          case "guardBuy":
            toast.add({
              title: "大航海",
              description: `${payload.username || "用户"} 开通了${guardName(
                payload.guardLevel,
              )}`,
              color: "warning",
              icon: "i-lucide-anchor",
              duration: 5000,
            });
            break;
        }
      },
    );

    const unlistenCleared = await listen("messages-cleared", () => {
      resetMessages();
    });

    const unlistenError = await listen<ErrorEvent>(
      "connection-error",
      (event) => {
        console.error("Connection error:", event.payload.error);
        toast.add({
          title: "弹幕连接错误",
          description: event.payload.error,
          color: "error",
          icon: "i-lucide-circle-alert",
        });
        connecting.value = false;
      },
    );

    return () => {
      unlistenSuccess();
      unlistenClosed();
      unlistenConnecting();
      unlistenMessage();
      unlistenCleared();
      unlistenError();
    };
  }

  return {
    connected,
    connecting,
    regularMessages,
    superChats,
    watchedUser,
    onlineCount,
    initListeners,
    connect,
    disconnect,
    reset,
    clearMessages,
  };
});
