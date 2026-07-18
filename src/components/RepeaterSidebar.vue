<script setup lang="ts">
import { ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { HttpRecord, RepeaterResponse } from "../types";

const props = defineProps<{
  initialRecord: HttpRecord | null;
}>();

const method = ref("GET");
const url = ref("https://httpbin.org/get");
const headersRaw = ref("User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36\nAccept: application/json");
const body = ref("");

const loading = ref(false);
const response = ref<RepeaterResponse | null>(null);

// Watch for initial record changes (when user clicks "Send to Repeater" from History)
watch(
  () => props.initialRecord,
  (newVal) => {
    if (newVal) {
      method.value = newVal.method;
      url.value = newVal.url;
      body.value = newVal.request_body || "";
      
      // Convert headers Map to raw text format
      let raw = "";
      for (const [k, v] of Object.entries(newVal.request_headers)) {
        raw += `${k}: ${v}\n`;
      }
      headersRaw.value = raw.trim();
    }
  },
  { immediate: true }
);

async function sendRequest() {
  if (!url.value.trim()) return;
  loading.value = true;
  response.value = null;

  // Parse headers from Key: Value lines
  const headersMap: Record<string, string> = {};
  headersRaw.value.split("\n").forEach((line) => {
    const colonIndex = line.indexOf(":");
    if (colonIndex !== -1) {
      const key = line.substring(0, colonIndex).trim();
      const val = line.substring(colonIndex + 1).trim();
      if (key) {
        headersMap[key] = val;
      }
    }
  });

  try {
    response.value = await invoke<RepeaterResponse>("send_repeater_request", {
      method: method.value,
      url: url.value.trim(),
      headers: headersMap,
      body: body.value,
    });
  } catch (err) {
    alert(`Repeater Request Failed: ${err}`);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <aside class="flex flex-col gap-2 rounded-lg bg-devsec-panel p-2.5 text-xs h-full border border-slate-800">
    <h3 class="text-xs font-semibold text-slate-200 border-b border-slate-700 pb-1.5 uppercase tracking-wider">Request Repeater</h3>
 
    <!-- Request Builder Form -->
    <div class="space-y-2 flex-1 overflow-y-auto pr-0.5">
      <div class="flex gap-1.5">
        <select v-model="method" class="rounded border border-slate-600 bg-slate-900 px-1.5 py-0.5 text-slate-200 font-bold text-[10px]">
          <option>GET</option>
          <option>POST</option>
          <option>PUT</option>
          <option>DELETE</option>
          <option>PATCH</option>
          <option>OPTIONS</option>
          <option>HEAD</option>
        </select>
        <input 
          v-model="url" 
          type="text" 
          class="flex-1 rounded border border-slate-600 bg-slate-900 px-2 py-0.5 text-slate-300 font-mono text-[10px]" 
          placeholder="URL"
        />
      </div>
 
      <!-- Headers Editor -->
      <div class="space-y-0.5">
        <span class="text-slate-400 font-semibold block text-[10px]">Headers (Key: Value):</span>
        <textarea 
          v-model="headersRaw" 
          class="w-full rounded border border-slate-600 bg-slate-900 px-2 py-1 font-mono text-[9px] h-16 text-slate-300"
          placeholder="Header-Name: Value"
        />
      </div>
 
      <!-- Body Editor -->
      <div class="space-y-0.5" v-if="method !== 'GET' && method !== 'HEAD' && method !== 'OPTIONS'">
        <span class="text-slate-400 font-semibold block text-[10px]">Request Body:</span>
        <textarea 
          v-model="body" 
          class="w-full rounded border border-slate-600 bg-slate-900 px-2 py-1 font-mono text-[9px] h-16 text-slate-300"
          placeholder="Request payload..."
        />
      </div>
 
      <button 
        class="w-full rounded bg-emerald-600 hover:bg-emerald-750 py-1 font-semibold text-white transition flex items-center justify-center gap-1 text-[11px]"
        :disabled="loading"
        @click="sendRequest"
      >
        <span v-if="loading" class="animate-spin border-2 border-white border-t-transparent rounded-full w-3 h-3"></span>
        {{ loading ? 'Sending...' : 'Send Request' }}
      </button>
 
      <!-- Response Panel -->
      <div v-if="response || loading" class="border-t border-slate-700 pt-2 space-y-1.5">
        <div class="flex items-center justify-between">
          <span class="font-semibold text-slate-300 text-[10px]">HTTP Response</span>
          <span 
            v-if="response"
            class="px-1 py-0.2 rounded font-mono font-bold text-[9px]"
            :class="response.status >= 200 && response.status < 300 ? 'bg-emerald-950 text-emerald-400' : 'bg-orange-950 text-orange-400'"
          >
            HTTP {{ response.status }}
          </span>
        </div>
 
        <div v-if="response" class="space-y-1.5 text-[9px]">
          <div>
            <span class="text-slate-400 font-semibold block">Response Headers:</span>
            <pre class="bg-slate-950 p-1 rounded overflow-x-auto text-[8px] font-mono text-slate-300 max-h-20">{{ JSON.stringify(response.headers, null, 2) }}</pre>
          </div>
          <div>
            <span class="text-slate-400 font-semibold block">Response Body:</span>
            <textarea 
              readonly
              :value="response.body"
              class="w-full rounded border border-slate-700 bg-slate-950 px-2 py-1 font-mono text-[8px] h-24 text-slate-300"
            />
          </div>
        </div>
      </div>
    </div>
  </aside>
</template>
