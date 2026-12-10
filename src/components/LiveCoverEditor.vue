<script setup lang="ts">
import { onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useToast } from "@nuxt/ui/composables";

interface CoverInfo {
  cover: string;
}

interface CoverUpdateResult {
  cover: string;
}

const toast = useToast();
const cover = ref("");
const loading = ref(false);
const uploading = ref(false);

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
    const data = await invoke<CoverInfo>("live_cover_get");
    cover.value = data.cover;
  } catch (error) {
    showError("读取直播封面失败", error);
  } finally {
    loading.value = false;
  }
}

async function pickFile() {
  if (uploading.value) return;

  try {
    const selection = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "图片", extensions: ["jpg", "jpeg", "png", "webp"] }],
    });
    const path = Array.isArray(selection) ? selection[0] : selection;
    if (!path) return;

    uploading.value = true;
    try {
      const result = await invoke<CoverUpdateResult>("live_cover_update", {
        path,
      });
      cover.value = result.cover;
      toast.add({
        title: "封面已提交审核",
        description: "审核通过后会在直播间展示",
        color: "success",
        icon: "i-lucide-image-up",
      });
    } catch (error) {
      showError("更新直播封面失败", error);
    } finally {
      uploading.value = false;
    }
  } catch (error) {
    showError("选择封面失败", error);
  }
}

onMounted(() => {
  void load();
});
</script>

<template>
  <section class="space-y-2">
    <div class="flex items-center justify-between">
      <h3 class="text-xs font-semibold text-toned">直播封面</h3>
      <UButton
        size="xs"
        variant="soft"
        icon="i-lucide-image-up"
        label="更换封面"
        :loading="uploading"
        :disabled="loading"
        @click="pickFile" />
    </div>

    <div
      class="relative aspect-video overflow-hidden rounded-lg border border-default bg-elevated/40">
      <img
        v-if="cover"
        :src="cover"
        alt="直播封面"
        class="h-full w-full object-cover" />
      <div
        v-else
        class="flex h-full items-center justify-center text-[10px] text-dimmed">
        <UIcon
          v-if="loading"
          name="i-lucide-loader-circle"
          class="mr-1 size-3.5 animate-spin text-primary" />
        {{ loading ? "正在读取封面…" : "暂无封面" }}
      </div>

      <div
        v-if="uploading"
        class="absolute inset-0 grid place-items-center bg-black/45 text-[10px] font-medium text-white">
        正在上传…
      </div>
    </div>

    <p class="text-[10px] leading-relaxed text-dimmed">
      支持 JPG / PNG / WebP，建议 16:9、宽度不超过 1024px；更换后需重新审核。
    </p>
  </section>
</template>
