<script setup lang="ts">
import { ref } from "vue";
import AddressBar from "../components/AddressBar.vue";
import DevOpsSidebar from "../components/DevOpsSidebar.vue";
import PentestSidebar from "../components/PentestSidebar.vue";
import { useBrowserStore } from "../stores/browser";

const browserStore = useBrowserStore();
const injectionTarget = ref("");

async function createTab() {
  await browserStore.addTab(browserStore.pendingUrl);
}

function applyPayloadToTarget() {
  if (browserStore.payloadToInject) {
    injectionTarget.value = browserStore.payloadToInject;
  }
}
</script>

<template>
  <main class="grid min-h-screen grid-cols-1 gap-3 p-3 lg:grid-cols-[260px_1fr_260px]">
    <PentestSidebar />

    <section class="space-y-3">
      <AddressBar />
      <div class="flex gap-2 rounded-lg bg-devsec-panel p-3 text-xs">
        <button class="rounded bg-devsec-accent px-3 py-1 font-semibold" @click="createTab">New Isolated Tab</button>
        <button class="rounded bg-orange-600 px-3 py-1 font-semibold" @click="applyPayloadToTarget">Inject Selected Payload</button>
        <input
          v-model="injectionTarget"
          class="flex-1 rounded border border-slate-600 bg-slate-900 px-2 py-1"
          placeholder="Injection target field (safe local harness)"
        />
      </div>

      <div class="flex flex-wrap gap-2 rounded-lg bg-devsec-panel p-3 text-xs">
        <button
          v-for="tab in browserStore.tabs"
          :key="tab.id"
          class="rounded px-3 py-1"
          :class="browserStore.activeTab?.id === tab.id ? 'bg-devsec-accent' : 'bg-slate-700'"
          @click="browserStore.setActiveTab(tab.id)"
        >
          {{ tab.title }}
        </button>
      </div>

      <iframe
        class="h-[60vh] w-full rounded-lg border border-slate-700 bg-white"
        :src="browserStore.activeTab?.url"
        sandbox="allow-same-origin allow-forms allow-scripts"
        referrerpolicy="no-referrer"
      />
    </section>

    <DevOpsSidebar />
  </main>
</template>
