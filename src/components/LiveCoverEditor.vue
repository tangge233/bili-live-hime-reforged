<script setup lang="ts">
import { onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToast } from "@nuxt/ui/composables";

interface CoverInfo {
  cover: string;
  allowUploadCoverTime: number;
}

interface CoverUpdateResult {
  cover: string;
  auditStatus: number;
  auditReason: string;
}

const MAX_BYTES = 8 * 1024 * 1024;
const ACCEPTED_TYPES = ["image/jpeg", "image/png", "image/webp"];

const toast = useToast();
const cover = ref("");
const loading = ref(false);
const uploading = ref(false);
const fileInput = ref<HTMLInputElement | null>(null);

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

function pickFile() {
  fileInput.value?.click();
}

function readBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = String(reader.result ?? "");
      resolve(result.slice(result.indexOf(",") + 1));
    };
    reader.onerror = () => reject(reader.error ?? new Error("读取图片失败"));
    reader.readAsDataURL(file);
  });
}

async function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  // Reset so selecting the same file again still fires a change event.
  input.value = "";
  if (!file || uploading.value) return;

  if (file.size > MAX_BYTES) {
    showError("封面图片过大", "图片不能超过 8 MB");
    return;
  }
  if (file.type && !ACCEPTED_TYPES.includes(file.type)) {
    showError("封面格式不支持", "仅支持 JPG、PNG、WebP 格式");
    return;
  }

  uploading.value = true;
  try {
    const data = await readBase64(file);
    const result = await invoke<CoverUpdateResult>("live_cover_update", {
      data,
    });
    cover.value = result.cover;
    toast.add({
      title: "封面已提交审核",
      description: result.auditReason || "审核通过后会在直播间展示",
      color: "success",
      icon: "i-lucide-image-up",
    });
  } catch (error) {
    showError("更新直播封面失败", error);
  } finally {
    uploading.value = false;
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

    <input
      ref="fileInput"
      type="file"
      accept="image/jpeg,image/png,image/webp"
      class="hidden"
      @change="onFileChange" />
  </section>
</template>
