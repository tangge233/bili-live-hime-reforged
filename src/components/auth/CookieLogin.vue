<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

const emit = defineEmits<{
  success: [];
}>();

const cookie = ref("");
const loading = ref(false);
const error = ref<string | null>(null);

async function handleSubmit() {
  if (!cookie.value.trim()) {
    error.value = "请输入您的小饼干~";
    return;
  }

  loading.value = true;
  error.value = null;

  try {
    await invoke("auth_login_cookie", { raw: cookie.value });
    emit("success");
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : String(cause);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <form class="space-y-3" @submit.prevent="handleSubmit">
    <UFormField label="Session Cookie">
      <UTextarea
        v-model="cookie"
        :rows="4"
        placeholder="将您的 Cookie 粘贴到此处……"
        class="w-full font-mono text-xs"
        @update:model-value="error = null" />
    </UFormField>

    <UAlert
      v-if="error"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="error" />

    <UButton
      type="submit"
      block
      :loading="loading"
      :disabled="!cookie.trim()"
      icon="i-lucide-cookie"
      label="通过 Cookie 登入" />

    <div class="rounded-lg bg-muted/60 p-2.5">
      <p class="text-[11px] leading-relaxed text-muted">
        <strong class="text-toned">如何获得 Cookie：</strong><br />
        1. 在浏览器中登入哔哩哔哩网站<br />
        2. 打开 Developer Tools (F12)<br />
        3. 找到网络请求<br />
        4. 复制以 "api.bilibili.com" 域请求的 Cookie 字段内容
      </p>
    </div>
  </form>
</template>
