<script setup lang="ts">
import { computed } from "vue";
import type { Comment, CommentUser } from "@/types/comment";

const props = withDefaults(
  defineProps<{
    comment: Comment;
    dense?: boolean;
    large?: boolean;
  }>(),
  {
    dense: false,
    large: false,
  },
);

const emit = defineEmits<{
  "select-user": [user: CommentUser];
}>();

const canSelectUser = computed(() => Boolean(props.comment.uid));

function selectUser() {
  if (!props.comment.uid) return;
  emit("select-user", {
    uid: props.comment.uid,
    username: props.comment.username,
    avatar: props.comment.avatar,
  });
}

const time = computed(() =>
  props.comment.timestamp.toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
  }),
);
</script>

<template>
  <div
    v-if="comment.type === 'enter'"
    class="px-2 py-0.5 text-muted"
    :class="large ? 'text-[12px]' : 'text-[11px]'">
    <button
      type="button"
      class="font-medium text-primary hover:underline disabled:cursor-default disabled:no-underline"
      :disabled="!canSelectUser"
      @click="selectUser">
      {{ comment.username }}
    </button>
    {{ comment.message }}
  </div>

  <div
    v-else-if="comment.type === 'gift'"
    class="my-0.5 flex items-center gap-1.5 rounded-md bg-primary/10 px-2 py-1"
    :class="large ? 'text-[12px]' : 'text-[11px]'">
    <UIcon name="i-lucide-gift" class="size-3.5 shrink-0 text-primary" />
    <span class="min-w-0 truncate">
      <button
        type="button"
        class="font-medium text-primary hover:underline disabled:cursor-default disabled:no-underline"
        :disabled="!canSelectUser"
        @click="selectUser">
        {{ comment.username }}
      </button>
      <span class="text-muted"> 送出 </span>
      <span class="font-medium text-toned">
        {{ comment.giftName }} ×{{ comment.giftCount }}
      </span>
    </span>
  </div>

  <div
    v-else
    class="flex items-start gap-1.5 rounded-md px-2 py-1 hover:bg-muted/40">
    <UAvatar
      :src="comment.avatar || '/akarin.webp'"
      :alt="comment.username"
      size="2xs"
      class="mt-0.5 shrink-0" />
    <div class="min-w-0 flex-1">
      <div class="flex items-baseline gap-1.5">
        <button
          type="button"
          class="truncate font-medium text-primary hover:underline disabled:cursor-default disabled:no-underline"
          :class="large ? 'text-[12px]' : 'text-[11px]'"
          :disabled="!canSelectUser"
          @click="selectUser">
          {{ comment.username }}
        </button>
        <UBadge
          v-if="comment.badge"
          color="neutral"
          variant="soft"
          size="sm"
          class="h-3.5 px-1 text-[9px]">
          {{ comment.badge }}
        </UBadge>
        <time
          class="ml-auto shrink-0 text-dimmed tabular-nums"
          :class="large ? 'text-[10px]' : 'text-[9px]'">
          {{ time }}
        </time>
      </div>
      <p
        class="break-words text-default"
        :class="[
          dense ? 'line-clamp-3' : '',
          large ? 'text-[13px] leading-[1.35]' : 'text-xs leading-4',
        ]">
        {{ comment.message }}
      </p>
    </div>
  </div>
</template>
