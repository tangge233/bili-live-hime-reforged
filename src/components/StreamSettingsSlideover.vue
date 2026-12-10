<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useToast } from "@nuxt/ui/composables";
import AppBottomSheet from "@/components/AppBottomSheet.vue";
import LiveAnnouncementEditor from "@/components/LiveAnnouncementEditor.vue";
import LiveCoverEditor from "@/components/LiveCoverEditor.vue";
import { useConfigStore } from "@/stores/config";
import { useLiveStore } from "@/stores/live";
import { fullStreamUrl, streamSecurityLabel } from "@/lib/stream";
import type { AppConfig } from "@/types/config";

const open = defineModel<boolean>("open", { default: false });

const configStore = useConfigStore();
const liveStore = useLiveStore();
const toast = useToast();

const savingTitle = ref(false);
const savingArea = ref(false);
const titleHistoryOpen = ref(false);
const revealed = ref<Record<string, boolean>>({});

const config = computed(() => configStore.config);
const streams = computed(() => config.value.streams);
const titleDraft = ref(config.value.roomTitle);
const titleFocused = ref(false);

watch(
  () => config.value.roomTitle,
  (value) => {
    if (!titleFocused.value) titleDraft.value = value;
  },
);

watch(open, (isOpen) => {
  if (isOpen) titleDraft.value = config.value.roomTitle;
});
const selectedParent = computed(() =>
  config.value.areaList.find((parent) => parent.id === config.value.categoryId),
);

const categoryItems = computed(() =>
  config.value.areaList.map((parent) => ({
    label: parent.name,
    value: parent.id,
  })),
);

const areaItems = computed(() =>
  (selectedParent.value?.list ?? []).map((area) => ({
    label: area.name,
    value: area.id,
  })),
);

interface AreaHistoryItem {
  id: string;
  label: string;
  parent: string;
}

const titleHistory = computed(() => config.value.titleHistory);

const areaHistoryItems = computed<AreaHistoryItem[]>(() => {
  const items: AreaHistoryItem[] = [];

  for (const id of config.value.areaHistory) {
    const parent = config.value.areaList.find((entry) =>
      entry.list.some((area) => area.id === id),
    );
    const area = parent?.list.find((entry) => entry.id === id);
    if (parent && area) {
      items.push({ id, label: area.name, parent: parent.name });
    }
  }

  return items;
});

function applyHistoryTitle(title: string) {
  titleDraft.value = title;
  titleHistoryOpen.value = false;
}

async function removeHistoryTitle(title: string) {
  try {
    configStore.replace(
      await invoke<AppConfig>("history_title_remove", { title }),
    );
  } catch (error) {
    toast.add({
      title: "删除历史标题失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }
}

async function applyHistoryArea(id: string) {
  if (savingArea.value) return;

  const parent = config.value.areaList.find((entry) =>
    entry.list.some((area) => area.id === id),
  );
  if (!parent) return;

  configStore.updateConfig({ categoryId: parent.id, areaId: id });
  await saveArea();
}

async function removeHistoryArea(id: string) {
  try {
    configStore.replace(
      await invoke<AppConfig>("history_area_remove", { areaId: id }),
    );
  } catch (error) {
    toast.add({
      title: "删除历史分区失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  }
}

const category = computed({
  get: () => config.value.categoryId,
  set: (value: string) => {
    configStore.updateConfig({ categoryId: value, areaId: "" });
  },
});

const area = computed({
  get: () => config.value.areaId,
  set: (value: string) => {
    configStore.updateConfig({ areaId: value });
  },
});

function onTitleInput(value: string) {
  titleDraft.value = value;
}

function onTitleBlur() {
  titleFocused.value = false;
  if (titleDraft.value !== config.value.roomTitle) {
    configStore.updateConfig({ roomTitle: titleDraft.value });
  }
}

function onTitleEnter(event: KeyboardEvent) {
  // Do not submit while an IME is composing a Chinese title.
  if (event.isComposing) return;
  event.preventDefault();
  void saveTitle();
}

async function saveTitle() {
  if (titleDraft.value.trim() === "" || savingTitle.value) return;

  savingTitle.value = true;
  try {
    await liveStore.saveTitle(titleDraft.value);
    titleDraft.value = config.value.roomTitle;
  } catch (error) {
    toast.add({
      title: "更新标题失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  } finally {
    savingTitle.value = false;
  }
}

async function saveArea() {
  savingArea.value = true;
  try {
    await liveStore.saveArea();
  } catch (error) {
    toast.add({
      title: "更新分区失败",
      description: error instanceof Error ? error.message : String(error),
      color: "error",
      icon: "i-lucide-circle-alert",
    });
  } finally {
    savingArea.value = false;
  }
}

function toggleKey(type: string) {
  revealed.value[type] = !revealed.value[type];
}
</script>

<template>
  <AppBottomSheet
    v-model:open="open"
    title="开播设置"
    description="标题、分区与推流信息">
    <template #body>
      <div class="space-y-4">
        <section class="space-y-2">
          <UFormField
            label="直播间标题"
            :description="`${titleDraft.length} 字`">
            <div class="flex gap-1.5">
              <UInput
                :model-value="titleDraft"
                placeholder="请输入直播标题…"
                class="flex-1"
                @update:model-value="onTitleInput"
                @focus="titleFocused = true"
                @blur="onTitleBlur"
                @keydown.enter="onTitleEnter" />
              <UButton
                size="sm"
                square
                icon="i-lucide-check"
                aria-label="更新标题"
                :loading="savingTitle"
                :disabled="titleDraft.trim() === ''"
                @click="saveTitle" />
              <UPopover
                v-model:open="titleHistoryOpen"
                :content="{ align: 'end' }">
                <UButton
                  size="sm"
                  square
                  color="neutral"
                  variant="outline"
                  icon="i-lucide-history"
                  aria-label="历史标题" />
                <template #content>
                  <div class="w-64 p-1">
                    <p class="px-2 py-1 text-[10px] text-muted">历史标题</p>
                    <div
                      v-if="titleHistory.length"
                      class="max-h-56 overflow-y-auto">
                      <div
                        v-for="title in titleHistory"
                        :key="title"
                        class="flex items-center gap-1 rounded-md px-1 hover:bg-elevated">
                        <button
                          type="button"
                          class="min-w-0 flex-1 truncate px-1 py-1.5 text-left text-xs text-default"
                          @click="applyHistoryTitle(title)">
                          {{ title }}
                        </button>
                        <UButton
                          size="xs"
                          square
                          variant="ghost"
                          color="neutral"
                          icon="i-lucide-x"
                          :aria-label="`删除历史标题：${title}`"
                          @click="removeHistoryTitle(title)" />
                      </div>
                    </div>
                    <p
                      v-else
                      class="px-2 py-3 text-center text-[10px] text-dimmed">
                      暂无历史标题
                    </p>
                  </div>
                </template>
              </UPopover>
            </div>
          </UFormField>
        </section>

        <section class="space-y-3">
          <div class="flex items-center justify-between">
            <h3 class="text-xs font-semibold text-toned">分区设置</h3>
            <UButton
              size="xs"
              variant="soft"
              icon="i-lucide-check"
              label="更新分区"
              :loading="savingArea"
              :disabled="config.areaId === ''"
              @click="saveArea" />
          </div>

          <UFormField label="分类">
            <USelect
              v-model="category"
              :items="categoryItems"
              placeholder="选择分类"
              class="w-full" />
          </UFormField>

          <UFormField label="子分区">
            <USelectMenu
              v-model="area"
              :items="areaItems"
              value-key="value"
              search-input
              placeholder="选择分区"
              :disabled="!config.categoryId"
              class="w-full" />
          </UFormField>

          <div v-if="areaHistoryItems.length" class="space-y-1.5">
            <p class="text-[10px] text-muted">历史分区</p>
            <div class="flex flex-wrap gap-1">
              <div
                v-for="item in areaHistoryItems"
                :key="item.id"
                class="inline-flex items-center gap-0.5 rounded-full border py-0.5 pr-0.5 pl-2 transition-colors"
                :class="
                  config.areaId === item.id
                    ? 'border-primary/40 bg-primary/10'
                    : 'border-default bg-elevated/40'
                ">
                <button
                  type="button"
                  class="text-[10px] disabled:cursor-not-allowed disabled:opacity-50"
                  :class="
                    config.areaId === item.id
                      ? 'text-primary'
                      : 'text-toned hover:text-highlighted'
                  "
                  :disabled="savingArea"
                  @click="applyHistoryArea(item.id)">
                  {{ item.parent }} · {{ item.label }}
                </button>
                <button
                  type="button"
                  class="grid size-4 shrink-0 place-items-center rounded-full text-dimmed hover:text-error"
                  :aria-label="`删除历史分区：${item.parent} · ${item.label}`"
                  @click="removeHistoryArea(item.id)">
                  <UIcon name="i-lucide-x" class="size-3" />
                </button>
              </div>
            </div>
          </div>
        </section>

        <USeparator label="公告与封面" />

        <LiveAnnouncementEditor v-if="open" />
        <LiveCoverEditor v-if="open" />

        <div class="flex gap-1.5">
          <UButton
            v-if="!config.isOpenLive"
            block
            size="sm"
            icon="i-lucide-radio"
            label="开始直播"
            :loading="liveStore.starting"
            :disabled="!liveStore.canStart"
            @click="liveStore.startStream" />
          <UButton
            v-else
            block
            size="sm"
            color="error"
            icon="i-lucide-square"
            label="停止直播"
            :loading="liveStore.stopping"
            @click="liveStore.requestStopStream" />
        </div>

        <template v-if="config.isOpenLive && config.streams.length > 0">
          <USeparator label="推流信息" />

          <section
            v-for="stream in streams"
            :key="stream.type"
            class="space-y-2 rounded-lg border border-default bg-elevated/40 p-2.5">
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-1.5">
                <UBadge color="primary" variant="soft" size="sm">
                  {{ stream.type.toUpperCase() }}
                </UBadge>
                <UBadge
                  v-if="streamSecurityLabel(stream)"
                  color="success"
                  variant="soft"
                  size="sm">
                  {{ streamSecurityLabel(stream) }}
                </UBadge>
              </div>
              <UTooltip text="复制完整推流地址">
                <UButton
                  size="xs"
                  variant="ghost"
                  square
                  icon="i-lucide-copy"
                  aria-label="复制完整推流地址"
                  @click="
                    liveStore.copy(fullStreamUrl(stream), '完整推流地址已复制')
                  " />
              </UTooltip>
            </div>

            <UFormField label="推流码" description="填入 OBS 的串流密钥">
              <div class="flex gap-1.5">
                <UInput
                  :model-value="stream.key"
                  :type="revealed[stream.type] ? 'text' : 'password'"
                  readonly
                  size="sm"
                  class="flex-1 font-mono text-[10px]" />
                <UButton
                  size="sm"
                  square
                  color="neutral"
                  variant="outline"
                  :icon="
                    revealed[stream.type] ? 'i-lucide-eye-off' : 'i-lucide-eye'
                  "
                  :aria-label="
                    revealed[stream.type] ? '隐藏推流码' : '显示推流码'
                  "
                  @click="toggleKey(stream.type)" />
                <UButton
                  size="sm"
                  square
                  color="neutral"
                  variant="outline"
                  icon="i-lucide-copy"
                  aria-label="复制推流码"
                  @click="liveStore.copy(stream.key, '推流码已复制')" />
              </div>
            </UFormField>

            <UFormField label="服务器地址">
              <div class="flex gap-1.5">
                <UInput
                  :model-value="stream.address"
                  readonly
                  size="sm"
                  class="flex-1 font-mono text-[10px]" />
                <UButton
                  size="sm"
                  square
                  color="neutral"
                  variant="outline"
                  icon="i-lucide-copy"
                  aria-label="复制服务器地址"
                  @click="liveStore.copy(stream.address, '推流地址已复制')" />
              </div>
            </UFormField>
          </section>
        </template>
      </div>
    </template>
  </AppBottomSheet>
</template>
