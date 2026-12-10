<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToast } from "@nuxt/ui/composables";

interface Announcement {
  content: string;
  ctime: string;
}

const MAX_LENGTH = 60;

const toast = useToast();
const content = ref("");
const savedContent = ref("");
const loading = ref(false);
const saving = ref(false);

const length = computed(() => Array.from(content.value).length);
const dirty = computed(() => content.value !== savedContent.value);

function showError(title: string, error: unknown) {
  toast.add({
    title,
    description: error instanceof Error ? error.message : String(error),
    color: "error",
    icon: "i-lucide-circle-alert",
  });
}

async function load() {
  loading.value = true;
  try {
    const data = await invoke<Announcement>("live_announcement_get");
    content.value = data.content;
    savedContent.value = data.content;
  } catch (error) {
    showError("读取直播公告失败", error);
  } finally {
    loading.value = false;
  }
}

async function save() {
  if (saving.value || !dirty.value) return;

  saving.value = true;
  try {
    const data = await invoke<Announcement>("live_announcement_update", {
      content: content.value,
    });
    content.value = data.content;
    savedContent.value = data.content;
    toast.add({
      title: "直播公告已更新",
      color: "success",
      icon: "i-lucide-check",
    });
  } catch (error) {
    showError("更新直播公告失败", error);
  } finally {
    saving.value = false;
  }
}

onMounted(() => {
  void load();
});
</script>

<template>
  <section class="space-y-2">
    <div class="flex items-center justify-between">
      <h3 class="text-xs font-semibold text-toned">直播公告</h3>
      <UButton
        size="xs"
        variant="soft"
        icon="i-lucide-check"
        label="保存公告"
        :loading="saving"
        :disabled="loading || !dirty"
        @click="save" />
    </div>

    <UTextarea
      v-model="content"
      :rows="3"
      :maxlength="MAX_LENGTH"
      :disabled="loading"
      placeholder="写点什么，让观众知道你的直播安排…"
      class="w-full" />

    <p class="text-right text-[10px] text-dimmed">
      {{ length }} / {{ MAX_LENGTH }}
    </p>
  </section>
</template>
