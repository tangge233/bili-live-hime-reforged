import { ref } from "vue";
import { useToast } from "@nuxt/ui/composables";
import { sendComment } from "@/api/live";
import {
  useRequestContext,
  useRoomAuth,
  useWbiKeys,
} from "@/composables/useRequestContext";
import type { CommentUser } from "@/types/comment";

/**
 * Shared danmaku composer and user-action state for the docked panel and the
 * floating window. Both render the same feed, send box and user modal, so the
 * behaviour lives here instead of being duplicated in each view.
 */
export function useCommentFeed() {
  const toast = useToast();

  const autoScroll = ref(true);
  const newMessage = ref("");
  const sending = ref(false);
  const userActionsOpen = ref(false);
  const selectedUser = ref<CommentUser | null>(null);

  async function send() {
    const message = newMessage.value.trim();
    if (!message || sending.value) return;

    sending.value = true;
    try {
      await sendComment(
        message,
        useRoomAuth(),
        useWbiKeys(),
        useRequestContext(),
      );
      newMessage.value = "";
    } catch (error) {
      toast.add({
        title: "发送失败",
        description: error instanceof Error ? error.message : String(error),
        color: "error",
        icon: "i-lucide-circle-alert",
      });
    } finally {
      sending.value = false;
    }
  }

  function onInputEnter(event: KeyboardEvent) {
    // Do not submit while an IME is composing a Chinese message.
    if (event.isComposing) return;
    void send();
  }

  function openUserActions(user: CommentUser) {
    selectedUser.value = user;
    userActionsOpen.value = true;
  }

  return {
    autoScroll,
    newMessage,
    sending,
    userActionsOpen,
    selectedUser,
    send,
    onInputEnter,
    openUserActions,
  };
}
