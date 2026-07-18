<script setup lang="ts">
import { ref } from "vue";
import { useBrowserStore } from "../stores/browser";
import type { HttpRecord } from "../types";

const browserStore = useBrowserStore();
const emit = defineEmits(["send-to-repeater"]);

function selectItem(item: HttpRecord) {
  browserStore.selectedHistoryItem = item;
}

function sendToRepeater(item: HttpRecord) {
  emit("send-to-repeater", item);
}
</script>

<template>
  <aside class="flex flex-col gap-2 rounded-lg bg-devsec-panel p-2.5 text-xs h-full border border-slate-800">
    <div class="flex items-center justify-between border-b border-slate-700 pb-1.5">
      <h3 class="text-xs font-semibold text-slate-200 uppercase tracking-wider">HTTP History</h3>
      <button 
        class="rounded bg-red-900/40 hover:bg-red-850 px-1.5 py-0.5 text-[9px] text-red-200 font-semibold"
        @click="browserStore.clearHistory"
      >
        Clear
      </button>
    </div>

    <!-- Requests list -->
    <div class="flex-1 overflow-y-auto space-y-1 pr-0.5 max-h-[45vh]">
      <div
        v-for="item in browserStore.httpHistory"
        :key="item.id"
        class="cursor-pointer rounded border p-1.5 transition hover:border-devsec-accent"
        :class="browserStore.selectedHistoryItem?.id === item.id ? 'border-devsec-accent bg-slate-800' : 'border-slate-800 bg-slate-900/40'"
        @click="selectItem(item)"
      >
        <div class="flex items-center justify-between gap-2">
          <span 
            class="px-1 py-0.2 rounded text-[9px] font-bold"
            :class="item.method === 'GET' ? 'bg-blue-900/40 text-blue-300' : 'bg-green-900/40 text-green-300'"
          >
            {{ item.method }}
          </span>
          <span 
            class="font-mono text-[9px] font-bold"
            :class="item.status >= 200 && item.status < 300 ? 'text-emerald-400' : 'text-orange-400'"
          >
            {{ item.status }}
          </span>
        </div>
        <p class="truncate text-slate-300 font-mono mt-1 text-[10px]" :title="item.url">{{ item.url }}</p>
        <p class="text-[8px] text-slate-500 text-right mt-0.5">{{ item.timestamp }}</p>
      </div>
      <p v-if="browserStore.httpHistory.length === 0" class="text-slate-500 text-center py-4 text-[10px]">
        No requests captured.
      </p>
    </div>

    <!-- Inspector details for selected request -->
    <div 
      v-if="browserStore.selectedHistoryItem" 
      class="border-t border-slate-700 pt-2 flex-1 flex flex-col gap-1.5 min-h-0"
    >
      <div class="flex items-center justify-between">
        <span class="font-semibold text-slate-300 text-[11px]">Inspector</span>
        <button
          class="rounded bg-devsec-accent px-1.5 py-0.5 text-[9px] font-bold text-white hover:opacity-90 transition"
          @click="sendToRepeater(browserStore.selectedHistoryItem)"
        >
          Send to Repeater
        </button>
      </div>

      <div class="flex-1 overflow-y-auto space-y-1.5 pr-0.5 text-[9px]">
        <div>
          <span class="text-slate-400 font-semibold block">Headers:</span>
          <pre class="bg-slate-950 p-1 rounded overflow-x-auto text-[8px] font-mono text-slate-300 max-h-20">{{ JSON.stringify(browserStore.selectedHistoryItem.request_headers, null, 2) }}</pre>
        </div>
        <div>
          <span class="text-slate-400 font-semibold block">Response Headers:</span>
          <pre class="bg-slate-950 p-1 rounded overflow-x-auto text-[8px] font-mono text-slate-300 max-h-20">{{ JSON.stringify(browserStore.selectedHistoryItem.response_headers, null, 2) }}</pre>
        </div>
      </div>
    </div>
  </aside>
</template>
