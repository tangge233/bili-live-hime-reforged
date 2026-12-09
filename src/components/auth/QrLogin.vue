<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import QrcodeVue from "qrcode.vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type QRStatus =
  "loading" | "pending" | "scanned" | "confirmed" | "expired" | "error";

interface QrStatusEvent {
  status: string;
}

const emit = defineEmits<{
  success: [];
}>();

const status = ref<QRStatus>("loading");
const qrCodeUrl = ref("");

let disposeListener: (() => void) | null = null;
let disposed = false;

async function generateQRCode() {
  status.value = "loading";
  qrCodeUrl.value = "";

  try {
    const data = await invoke<{ url: string }>("auth_qr_start");
    qrCodeUrl.value = data.url;
    status.value = "pending";
  } catch (error) {
    console.error("Failed to generate QR code:", error);
    status.value = "error";
  }
}

function handleQrStatus(event: QrStatusEvent) {
  switch (event.status) {
    case "scanned":
      status.value = "scanned";
      break;
    case "confirmed":
      status.value = "confirmed";
      emit("success");
      break;
    case "expired":
      status.value = "expired";
      break;
  }
}

onMounted(async () => {
  const stop = await listen<QrStatusEvent>("auth-qr-status", ({ payload }) => {
    handleQrStatus(payload);
  });

  if (disposed) {
    stop();
  } else {
    disposeListener = stop;
  }

  void generateQRCode();
});

onUnmounted(() => {
  disposed = true;
  disposeListener?.();
  void invoke("auth_qr_cancel");
});

const statusText = () => {
  switch (status.value) {
    case "loading":
      return "生成二维码中…";
    case "pending":
      return "请使用哔哩哔哩 App 扫码";
    case "scanned":
      return "已扫码，请在手机上确认";
    case "confirmed":
      return "登入成功！";
    case "expired":
      return "二维码已失效";
    case "error":
      return "二维码生成失败";
  }
};
</script>

<template>
  <div class="space-y-3">
    <div
      class="relative mx-auto aspect-square w-full max-w-[190px] overflow-hidden rounded-xl border border-default bg-white p-2">
      <QrcodeVue
        v-if="qrCodeUrl && status !== 'expired' && status !== 'error'"
        :value="qrCodeUrl"
        :size="176"
        level="M"
        render-as="svg"
        class="h-full w-full" />

      <div
        v-if="status === 'loading'"
        class="absolute inset-0 flex items-center justify-center bg-elevated/90">
        <UIcon
          name="i-lucide-loader-circle"
          class="size-6 animate-spin text-primary" />
      </div>

      <div
        v-else-if="status === 'expired' || status === 'error'"
        class="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-elevated/95 text-center">
        <UIcon name="i-lucide-circle-x" class="size-7 text-error" />
        <UButton
          size="xs"
          variant="soft"
          icon="i-lucide-refresh-cw"
          label="刷新"
          @click="generateQRCode" />
      </div>

      <div
        v-else-if="status === 'scanned'"
        class="absolute inset-0 flex items-center justify-center bg-elevated/80">
        <UIcon name="i-lucide-circle-check-big" class="size-10 text-success" />
      </div>

      <div
        v-else-if="status === 'confirmed'"
        class="absolute inset-0 flex items-center justify-center bg-elevated/90">
        <UIcon name="i-lucide-circle-check-big" class="size-10 text-success" />
      </div>
    </div>

    <div class="flex items-center justify-center gap-1.5 text-xs text-muted">
      <UIcon
        v-if="status === 'loading' || status === 'scanned'"
        name="i-lucide-loader-circle"
        class="size-3.5 animate-spin text-primary" />
      <UIcon
        v-else-if="status === 'confirmed'"
        name="i-lucide-circle-check"
        class="size-3.5 text-success" />
      <UIcon
        v-else-if="status === 'expired' || status === 'error'"
        name="i-lucide-circle-x"
        class="size-3.5 text-error" />
      <span>{{ statusText() }}</span>
    </div>

    <UButton
      v-if="status === 'pending' || status === 'scanned'"
      color="neutral"
      variant="soft"
      size="sm"
      block
      icon="i-lucide-refresh-cw"
      label="刷新二维码"
      @click="generateQRCode" />

    <p class="text-center text-[11px] leading-relaxed text-dimmed">
      打开哔哩哔哩 App，扫描二维码并确认登入。
    </p>
  </div>
</template>
