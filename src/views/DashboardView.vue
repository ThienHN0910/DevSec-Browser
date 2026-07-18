<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import AddressBar from "../components/AddressBar.vue";
import HttpHistorySidebar from "../components/HttpHistorySidebar.vue";
import RepeaterSidebar from "../components/RepeaterSidebar.vue";
import { useBrowserStore } from "../stores/browser";
import type { HttpRecord } from "../types";

const browserStore = useBrowserStore();
const selectedRecordForRepeater = ref<HttpRecord | null>(null);
const activeView = ref<'browser' | 'tools'>('browser');

const showTabsSidebar = ref(true);
const showUrlBar = ref(true);

function handleFrameMessage(event: MessageEvent) {
  if (event.data && event.data.type === 'navigate' && typeof event.data.url === 'string') {
    browserStore.navigate(event.data.url);
  }
}

function onSendToRepeater(record: HttpRecord) {
  selectedRecordForRepeater.value = record;
  activeView.value = 'tools';
}

const webviewContainer = ref<HTMLElement | null>(null);
let resizeObserver: ResizeObserver | null = null;

function updateWebviewBounds() {
  if (webviewContainer.value) {
    const rect = webviewContainer.value.getBoundingClientRect();
    invoke('browser_resize', { 
      x: rect.x, 
      y: rect.y, 
      width: rect.width, 
      height: rect.height 
    }).catch(console.error);
  }
}

watch(activeView, (newView) => {
  if (newView === 'browser') {
    invoke('browser_show', { show: true }).catch(console.error);
    // delay slightly to allow DOM to render container before resizing
    setTimeout(updateWebviewBounds, 50);
  } else {
    invoke('browser_show', { show: false }).catch(console.error);
  }
});

onMounted(async () => {
  window.addEventListener('message', handleFrameMessage);
  
  resizeObserver = new ResizeObserver(() => {
    if (activeView.value === 'browser') {
      updateWebviewBounds();
    }
  });

  // Start observing once the container is available (we need a watch for the ref itself or wait for next tick)
  setTimeout(() => {
    if (webviewContainer.value && resizeObserver) {
      resizeObserver.observe(webviewContainer.value);
    }
  }, 100);

  if (browserStore.activeTab) {
    await browserStore.navigate(browserStore.activeTab.url);
  }
});

onUnmounted(() => {
  window.removeEventListener('message', handleFrameMessage);
  if (resizeObserver) resizeObserver.disconnect();
});

async function createTab() {
  await browserStore.addTab(browserStore.pendingUrl);
}
</script>

<template>
  <div class="min-h-screen bg-slate-950 flex flex-col">
    <!-- Top Mode Switcher Bar -->
    <header class="flex justify-between items-center bg-slate-900 border-b border-slate-800 px-4 py-1.5 text-xs">
      <div class="flex gap-2">
        <button 
          class="px-3.5 py-1 rounded font-semibold transition"
          :class="activeView === 'browser' ? 'bg-devsec-accent text-white shadow' : 'text-slate-400 hover:text-slate-200'"
          @click="activeView = 'browser'"
        >
          🌐 Web Browser
        </button>
        <button 
          class="px-3.5 py-1 rounded font-semibold transition"
          :class="activeView === 'tools' ? 'bg-devsec-accent text-white shadow' : 'text-slate-400 hover:text-slate-200'"
          @click="activeView = 'tools'"
        >
          🛠️ HTTP History & Repeater
        </button>
      </div>

      <!-- Quick toggles for Browser View -->
      <div v-if="activeView === 'browser'" class="flex items-center gap-1.5">
        <button 
          class="px-2.5 py-1 rounded text-[10px] font-semibold border transition"
          :class="showTabsSidebar ? 'bg-slate-800 border-slate-700 text-slate-200' : 'bg-slate-900/30 border-transparent text-slate-500 hover:text-slate-300'"
          @click="showTabsSidebar = !showTabsSidebar"
        >
          📑 Tabs Sidebar: {{ showTabsSidebar ? 'ON' : 'OFF' }}
        </button>
        <button 
          class="px-2.5 py-1 rounded text-[10px] font-semibold border transition"
          :class="showUrlBar ? 'bg-slate-800 border-slate-700 text-slate-200' : 'bg-slate-900/30 border-transparent text-slate-500 hover:text-slate-300'"
          @click="showUrlBar = !showUrlBar"
        >
          🔍 URL Bar: {{ showUrlBar ? 'ON' : 'OFF' }}
        </button>
      </div>

      <div class="text-[10px] text-slate-500 font-mono hidden sm:block">
        UA: Chrome Simulator (Active)
      </div>
    </header>

    <!-- Main Workspace -->
    <main class="flex-1 p-3 min-h-0 flex flex-row gap-3">
      
      <!-- Left sidebar for tab management (collapsible) -->
      <aside 
        v-if="activeView === 'browser' && showTabsSidebar" 
        class="w-52 rounded-lg bg-devsec-panel p-3 text-xs flex flex-col gap-3 border border-slate-800 transition-all duration-300 shrink-0"
      >
        <div class="flex items-center justify-between border-b border-slate-800 pb-2">
          <span class="font-semibold text-slate-300 uppercase tracking-wider text-[10px]">Browser Tabs</span>
          <button 
            class="rounded bg-devsec-accent/25 hover:bg-devsec-accent/40 text-devsec-accent px-2 py-0.5 font-bold transition text-[10px]"
            @click="createTab"
          >
            + New
          </button>
        </div>
        
        <div class="flex-1 overflow-y-auto space-y-1.5 pr-0.5">
          <div
            v-for="tab in browserStore.tabs"
            :key="tab.id"
            class="group flex items-center justify-between rounded px-2.5 py-1.5 cursor-pointer transition border"
            :class="browserStore.activeTab?.id === tab.id ? 'bg-devsec-accent border-devsec-accent text-white' : 'bg-slate-900/50 border-slate-800/80 text-slate-400 hover:text-slate-200'"
            @click="browserStore.setActiveTab(tab.id)"
          >
            <span class="truncate text-[11px] font-medium flex-1 mr-1">{{ tab.title }}</span>
            <span 
              class="opacity-0 group-hover:opacity-100 hover:text-red-400 font-bold text-slate-300 cursor-pointer px-1 text-[12px] transition"
              @click.stop="browserStore.closeTab(tab.id)"
            >
              &times;
            </span>
          </div>
        </div>
      </aside>

      <!-- Center / Main content area -->
      <div class="flex-1 flex flex-col gap-3 min-h-0">
        
        <!-- VIEW 1: Browser -->
        <section v-if="activeView === 'browser'" class="flex-1 flex flex-col gap-3 min-h-0">
          <AddressBar v-if="showUrlBar" />
          
          <!-- Native Webview Placeholder -->
          <div
            ref="webviewContainer"
            class="flex-1 w-full rounded-lg border border-slate-700 bg-white"
          ></div>
        </section>

        <!-- VIEW 2: HTTP Tools (History & Repeater 2-column layout) -->
        <section v-else class="grid grid-cols-1 md:grid-cols-[1fr_1.2fr] gap-3 h-full min-h-[82vh]">
          <HttpHistorySidebar @send-to-repeater="onSendToRepeater" />
          <RepeaterSidebar :initialRecord="selectedRecordForRepeater" />
        </section>
      </div>
    </main>
  </div>
</template>
