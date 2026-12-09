<script setup lang="ts">
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToast } from "@nuxt/ui/composables";
import type { CommentUser } from "@/types/comment";
import { useConfigStore } from "@/stores/config";

const open = defineModel<boolean>("open", { default: false });

const props = defineProps<{
  user: CommentUser | null;
}>();

const configStore = useConfigStore();
const toast = useToast();
const pending = ref<string | null>(null);

const isSelf = computed(() => props.user?.uid === configStore.config.uid);
const uid = computed(() => (props.user ? String(props.user.uid) : ""));

async function runAction(
  key: string,
  action: () => Promise<unknown>,
  success: string,
) {
  if (!props.user || isSelf.value || pending.value) return;

  pending.value = key;
  try {
    await action();
    toast.add({
      title: success,
      color: "success",
      icon: "i-lucide-check",
    });
    open.value = false;
  } catch (error) {
    toast.add({
      title: "操作失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  } finally {
    pending.value = null;
  }
}

function muteOneHour() {
  void runAction(
    "mute-1h",
    () => invoke("manager_silent_add", { uid: uid.value, hour: "1" }),
    "已禁言 1 小时",
  );
}

function muteOneDay() {
  void runAction(
    "mute-24h",
    () => invoke("manager_silent_add", { uid: uid.value, hour: "24" }),
    "已禁言 24 小时",
  );
}

function muteForever() {
  void runAction(
    "mute-forever",
    () => invoke("manager_silent_add", { uid: uid.value, hour: "-1" }),
    "已永久禁言",
  );
}

function unmute() {
  void runAction(
    "unmute",
    () => invoke("manager_silent_remove", { uid: uid.value }),
    "已解除禁言",
  );
}

function makeAdmin() {
  void runAction(
    "admin",
    () => invoke("manager_admin_add", { uid: uid.value }),
    "已设为房管",
  );
}

function removeAdmin() {
  void runAction(
    "remove-admin",
    () => invoke("manager_admin_remove", { uid: uid.value }),
    "已撤销房管",
  );
}
</script>

<template>
  <UModal
    v-model:open="open"
    title="用户操作"
    description="快捷管理该用户"
    :ui="{ content: 'max-w-sm' }">
    <template #body>
      <div v-if="user" class="space-y-4">
        <div
          class="flex items-center gap-3 rounded-xl border border-default bg-elevated/30 p-3">
          <UAvatar
            :src="user.avatar || '/akarin.webp'"
            :alt="user.username"
            size="lg" />
          <div class="min-w-0">
            <p class="truncate text-sm font-semibold text-highlighted">
              {{ user.username }}
            </p>
            <p class="font-mono text-[10px] text-muted">UID {{ user.uid }}</p>
          </div>
        </div>

        <p v-if="isSelf" class="text-xs text-warning">
          不能对自己执行管理操作。
        </p>

        <div class="space-y-2">
          <p
            class="px-1 text-[10px] font-semibold tracking-wider text-dimmed uppercase">
            禁言
          </p>
          <div class="grid grid-cols-3 gap-1.5">
            <UButton
              block
              size="xs"
              color="warning"
              variant="soft"
              label="1 小时"
              :loading="pending === 'mute-1h'"
              :disabled="isSelf || pending !== null"
              @click="muteOneHour" />
            <UButton
              block
              size="xs"
              color="warning"
              variant="soft"
              label="24 小时"
              :loading="pending === 'mute-24h'"
              :disabled="isSelf || pending !== null"
              @click="muteOneDay" />
            <UButton
              block
              size="xs"
              color="warning"
              variant="soft"
              label="永久"
              :loading="pending === 'mute-forever'"
              :disabled="isSelf || pending !== null"
              @click="muteForever" />
          </div>
        </div>

        <div class="space-y-2">
          <p
            class="px-1 text-[10px] font-semibold tracking-wider text-dimmed uppercase">
            管理
          </p>
          <div class="grid grid-cols-3 gap-1.5">
            <UButton
              block
              size="xs"
              color="neutral"
              variant="soft"
              label="解除禁言"
              :loading="pending === 'unmute'"
              :disabled="isSelf || pending !== null"
              @click="unmute" />
            <UButton
              block
              size="xs"
              color="neutral"
              variant="soft"
              label="设为房管"
              :loading="pending === 'admin'"
              :disabled="isSelf || pending !== null"
              @click="makeAdmin" />
            <UButton
              block
              size="xs"
              color="error"
              variant="soft"
              label="撤销房管"
              :loading="pending === 'remove-admin'"
              :disabled="isSelf || pending !== null"
              @click="removeAdmin" />
          </div>
        </div>
      </div>
    </template>

    <template #footer>
      <UButton
        block
        color="neutral"
        variant="outline"
        size="sm"
        label="关闭"
        @click="open = false" />
    </template>
  </UModal>
</template>
