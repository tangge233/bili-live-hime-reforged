<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useToast } from "@nuxt/ui/composables";
import SlideoverHeader from "@/components/SlideoverHeader.vue";
import { useConfigStore } from "@/stores/config";
import { useRelayStore } from "@/stores/relay";

const open = defineModel<boolean>("open", { default: false });

const configStore = useConfigStore();
const relayStore = useRelayStore();
const toast = useToast();
const dark = computed(() => configStore.config.theme === "dark");
const danmakuSyncWithLive = computed(
  () => configStore.config.danmakuSyncWithLive,
);
const danmakuAutoConnectOnStart = computed(
  () => configStore.config.danmakuAutoConnectOnStart,
);
const closeToTray = computed(() => configStore.config.closeToTray);
const relayEnabled = computed(() => configStore.config.relayEnabled);
const relayAutoStartLive = computed(
  () => configStore.config.relayAutoStartLive,
);
const relayAutoStopLive = computed(() => configStore.config.relayAutoStopLive);
const relayKey = ref(configStore.config.relayStreamKey);
const relayPort = ref(String(configStore.config.relayPort));

watch(
  () => configStore.config.relayPort,
  (value) => {
    relayPort.value = String(value);
  },
);

watch(
  () => configStore.config.relayStreamKey,
  (value) => {
    relayKey.value = value;
  },
);

function setDark(value: boolean) {
  configStore.updateConfig({ theme: value ? "dark" : "light" });
}

function setDanmakuSyncWithLive(value: boolean) {
  configStore.updateConfig({ danmakuSyncWithLive: value });
}

function setDanmakuAutoConnectOnStart(value: boolean) {
  configStore.updateConfig({ danmakuAutoConnectOnStart: value });
}

function setCloseToTray(value: boolean) {
  configStore.updateConfig({ closeToTray: value });
}

function setRelayEnabled(value: boolean) {
  configStore.updateConfig({ relayEnabled: value });
}

function setRelayAutoStartLive(value: boolean) {
  configStore.updateConfig({ relayAutoStartLive: value });
}

function setRelayAutoStopLive(value: boolean) {
  configStore.updateConfig({ relayAutoStopLive: value });
}

function setRelayKey(value: string) {
  // Keep the field editable while typing; only commit a valid value on blur.
  relayKey.value = value.replace(/[^A-Za-z0-9_-]/g, "").slice(0, 64);
}

function commitRelayKey() {
  const key = relayKey.value.trim();

  if (!key) {
    relayKey.value = configStore.config.relayStreamKey;
    toast.add({
      title: "串流密钥不能为空",
      color: "warning",
      icon: "i-lucide-clock",
    });
    return;
  }

  if (key !== configStore.config.relayStreamKey) {
    configStore.updateConfig({ relayStreamKey: key });
  }
}

function commitRelayPort() {
  const value = Number(relayPort.value);

  if (Number.isInteger(value) && value >= 1024 && value <= 65535) {
    configStore.updateConfig({ relayPort: value });
    return;
  }

  relayPort.value = String(configStore.config.relayPort);
  toast.add({
    title: "端口无效",
    description: "监听端口必须在 1024-65535 之间",
    color: "warning",
    icon: "i-lucide-clock",
  });
}

async function copy(value: string, label: string) {
  try {
    await navigator.clipboard.writeText(value);
    toast.add({
      title: label,
      color: "success",
      icon: "i-lucide-copy-check",
    });
  } catch (error) {
    toast.add({
      title: "复制失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }
}

function openExternal(url: string) {
  void openUrl(url);
}
</script>

<template>
  <USlideover
    v-model:open="open"
    :close="false"
    title="设置"
    description="外观与关于"
    :ui="{
      content: 'w-full max-w-none',
      body: 'space-y-4 p-3',
    }">
    <template #header="{ close }">
      <SlideoverHeader title="设置" description="外观与关于" @back="close" />
    </template>

    <template #body>
      <section class="rounded-xl border border-default bg-elevated/30 p-3">
        <div class="flex items-center justify-between gap-3">
          <div class="flex items-center gap-2.5">
            <div
              class="grid size-8 place-items-center rounded-lg bg-primary/10 text-primary">
              <UIcon
                :name="dark ? 'i-lucide-moon' : 'i-lucide-sun'"
                class="size-4" />
            </div>
            <div>
              <p class="text-xs font-medium text-highlighted">深色模式</p>
              <p class="text-[10px] text-muted">跟随你的习惯切换主题</p>
            </div>
          </div>
          <USwitch :model-value="dark" @update:model-value="setDark" />
        </div>
      </section>

      <section class="space-y-1">
        <h3
          class="px-1 text-[10px] font-semibold tracking-wider text-dimmed uppercase">
          窗口
        </h3>
        <div
          class="flex items-center justify-between gap-3 rounded-xl border border-default bg-elevated/30 p-3">
          <div class="flex items-center gap-2.5">
            <div
              class="grid size-8 place-items-center rounded-lg bg-primary/10 text-primary">
              <UIcon name="i-lucide-panel-top" class="size-4" />
            </div>
            <div>
              <p class="text-xs font-medium text-highlighted">
                关闭时最小化到托盘
              </p>
              <p class="text-[10px] text-muted">主窗口关闭后继续在后台运行</p>
            </div>
          </div>
          <USwitch
            :model-value="closeToTray"
            @update:model-value="setCloseToTray" />
        </div>
        <div class="rounded-xl border border-default bg-elevated/30 p-3">
          <div
            class="flex items-center gap-2 text-[10px] font-semibold text-toned">
            <UIcon name="i-lucide-keyboard" class="size-3.5 text-muted" />
            全局快捷键
          </div>
          <div class="mt-2 space-y-1 text-[10px] text-muted">
            <div class="flex items-center justify-between gap-2">
              <span>显示 / 隐藏弹幕窗</span>
              <kbd
                class="rounded bg-muted px-1 py-0.5 font-mono text-[9px] text-toned">
                Ctrl/⌘ + Shift + H
              </kbd>
            </div>
            <div class="flex items-center justify-between gap-2">
              <span>开始 / 停止直播</span>
              <kbd
                class="rounded bg-muted px-1 py-0.5 font-mono text-[9px] text-toned">
                Ctrl/⌘ + Shift + L
              </kbd>
            </div>
            <div class="flex items-center justify-between gap-2">
              <span>显示主窗口</span>
              <kbd
                class="rounded bg-muted px-1 py-0.5 font-mono text-[9px] text-toned">
                Ctrl/⌘ + Shift + M
              </kbd>
            </div>
          </div>
        </div>
      </section>

      <section class="space-y-1">
        <h3
          class="px-1 text-[10px] font-semibold tracking-wider text-dimmed uppercase">
          推流转发
        </h3>
        <div
          class="flex items-center justify-between gap-3 rounded-xl border border-default bg-elevated/30 p-3">
          <div class="flex items-center gap-2.5">
            <div
              class="grid size-8 place-items-center rounded-lg bg-primary/10 text-primary">
              <UIcon name="i-lucide-radio-tower" class="size-4" />
            </div>
            <div>
              <p class="text-xs font-medium text-highlighted">本地推流转发</p>
              <p class="text-[10px] text-muted">
                OBS 推流到本机，再由程序转发到哔哩哔哩
              </p>
            </div>
          </div>
          <USwitch
            :model-value="relayEnabled"
            @update:model-value="setRelayEnabled" />
        </div>

        <div
          v-if="relayEnabled"
          class="space-y-3 rounded-xl border border-default bg-elevated/20 p-3">
          <UFormField label="监听端口">
            <UInput
              v-model="relayPort"
              type="number"
              size="sm"
              class="w-full font-mono"
              @blur="commitRelayPort"
              @keydown.enter="commitRelayPort" />
          </UFormField>

          <UFormField label="OBS 串流密钥">
            <div class="flex gap-1.5">
              <UInput
                :model-value="relayKey"
                size="sm"
                class="flex-1 font-mono"
                @update:model-value="setRelayKey"
                @blur="commitRelayKey"
                @keydown.enter="commitRelayKey" />
              <UButton
                size="sm"
                square
                color="neutral"
                variant="outline"
                icon="i-lucide-copy"
                aria-label="复制 OBS 串流密钥"
                @click="copy(relayKey, '串流密钥已复制')" />
            </div>
          </UFormField>

          <UFormField label="OBS 服务器">
            <div class="flex gap-1.5">
              <UInput
                :model-value="relayStore.obsServer"
                readonly
                size="sm"
                class="flex-1 font-mono text-[10px]" />
              <UButton
                size="sm"
                square
                color="neutral"
                variant="outline"
                icon="i-lucide-copy"
                aria-label="复制 OBS 服务器地址"
                @click="copy(relayStore.obsServer, 'OBS 服务器地址已复制')" />
            </div>
          </UFormField>

          <div class="space-y-2">
            <div class="flex items-center justify-between gap-3">
              <span class="text-[11px] text-toned">OBS 开始推流时自动开播</span>
              <USwitch
                :model-value="relayAutoStartLive"
                size="sm"
                @update:model-value="setRelayAutoStartLive" />
            </div>
            <div class="flex items-center justify-between gap-3">
              <span class="text-[11px] text-toned">OBS 停止推流时自动下播</span>
              <USwitch
                :model-value="relayAutoStopLive"
                size="sm"
                @update:model-value="setRelayAutoStopLive" />
            </div>
          </div>

          <div class="rounded-lg bg-muted/60 p-2.5 text-[10px]">
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-1.5">
                <span
                  class="size-1.5 rounded-full"
                  :class="relayStore.phaseDotClass" />
                <span class="text-toned">{{ relayStore.phaseText }}</span>
              </div>
              <UButton
                size="xs"
                variant="ghost"
                icon="i-lucide-refresh-cw"
                label="重启"
                @click="relayStore.restart()" />
            </div>
            <p v-if="relayStore.message" class="mt-1 text-dimmed">
              {{ relayStore.message }}
            </p>
            <p class="mt-1 text-dimmed">
              需要系统已安装 ffmpeg，监听仅绑定 127.0.0.1。
            </p>
          </div>
        </div>
      </section>

      <section class="space-y-1">
        <h3
          class="px-1 text-[10px] font-semibold tracking-wider text-dimmed uppercase">
          弹幕
        </h3>
        <div
          class="flex items-center justify-between gap-3 rounded-xl border border-default bg-elevated/30 p-3">
          <div class="flex items-center gap-2.5">
            <div
              class="grid size-8 place-items-center rounded-lg bg-primary/10 text-primary">
              <UIcon name="i-lucide-radio" class="size-4" />
            </div>
            <div>
              <p class="text-xs font-medium text-highlighted">随直播同步</p>
              <p class="text-[10px] text-muted">开播后自动连接，下播后断开</p>
            </div>
          </div>
          <USwitch
            :model-value="danmakuSyncWithLive"
            @update:model-value="setDanmakuSyncWithLive" />
        </div>
        <div
          class="flex items-center justify-between gap-3 rounded-xl border border-default bg-elevated/30 p-3">
          <div class="flex items-center gap-2.5">
            <div
              class="grid size-8 place-items-center rounded-lg bg-primary/10 text-primary">
              <UIcon name="i-lucide-power" class="size-4" />
            </div>
            <div>
              <p class="text-xs font-medium text-highlighted">启动时自动连接</p>
              <p class="text-[10px] text-muted">软件启动并验证身份后自动连接</p>
            </div>
          </div>
          <USwitch
            :model-value="danmakuAutoConnectOnStart"
            @update:model-value="setDanmakuAutoConnectOnStart" />
        </div>
      </section>

      <section class="space-y-1">
        <h3
          class="px-1 text-[10px] font-semibold tracking-wider text-dimmed uppercase">
          链接
        </h3>
        <UButton
          color="neutral"
          variant="ghost"
          block
          class="justify-between px-2 py-2.5"
          @click="
            openExternal('https://github.com/Rsplwe/bili-live-hime/issues')
          ">
          <span class="flex items-center gap-2.5">
            <UIcon name="i-lucide-bug" class="size-4 text-muted" />
            <span class="text-xs">报告错误</span>
          </span>
          <UIcon name="i-lucide-external-link" class="size-3.5 text-dimmed" />
        </UButton>
        <UButton
          color="neutral"
          variant="ghost"
          block
          class="justify-between px-2 py-2.5"
          @click="openExternal('https://github.com/Rsplwe/bili-live-hime')">
          <span class="flex items-center gap-2.5">
            <UIcon name="i-lucide-folder-git-2" class="size-4 text-muted" />
            <span class="text-xs">项目主页</span>
          </span>
          <UIcon name="i-lucide-external-link" class="size-3.5 text-dimmed" />
        </UButton>
      </section>

      <USeparator />

      <section class="space-y-1 px-1 text-center">
        <p class="text-[10px] leading-relaxed text-muted">
          本项目为
          <span class="font-semibold text-toned">非官方实现</span>
          ，与哔哩哔哩官方无任何关联
        </p>
        <p class="text-[10px] text-dimmed">哔哩哔哩直播姬（仮）</p>
        <p class="text-[10px] text-dimmed">Created by Rsplwe</p>
      </section>
    </template>
  </USlideover>
</template>
