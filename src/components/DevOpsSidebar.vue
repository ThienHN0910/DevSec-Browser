<script setup lang="ts">
import { ref } from "vue";
import { useDevopsStore } from "../stores/devops";

const devopsStore = useDevopsStore();
const host = ref("127.0.0.1");
const service = ref("pm2");
const action = ref("restart");
const logs = ref('127.0.0.1 - - [17/Jul/2026] "GET /admin HTTP/1.1" 404 12');

async function runActions() {
  await Promise.all([
    devopsStore.runPortScan(host.value),
    devopsStore.refreshMetrics(),
    devopsStore.controlService(service.value, action.value),
    devopsStore.analyzeLogs(logs.value),
  ]);
}
</script>

<template>
  <aside class="space-y-3 rounded-lg bg-devsec-panel p-4 text-xs">
    <h3 class="text-sm font-semibold">DevOps ChatOps</h3>
    <input v-model="host" class="w-full rounded border border-slate-600 bg-slate-900 px-2 py-1" placeholder="Host" />
    <div class="grid grid-cols-2 gap-2">
      <input v-model="service" class="rounded border border-slate-600 bg-slate-900 px-2 py-1" placeholder="service" />
      <select v-model="action" class="rounded border border-slate-600 bg-slate-900 px-2 py-1">
        <option value="restart">restart</option>
        <option value="reload">reload</option>
        <option value="status">status</option>
      </select>
    </div>
    <textarea v-model="logs" class="h-20 w-full rounded border border-slate-600 bg-slate-900 px-2 py-1" />
    <button class="w-full rounded bg-emerald-600 px-3 py-2 font-semibold" @click="runActions">Run</button>

    <div class="space-y-2 rounded bg-slate-900 p-2">
      <p>CPU/RAM/Disk: {{ devopsStore.metrics?.cpu_percent ?? 0 }}% / {{ devopsStore.metrics?.ram_percent ?? 0 }}% / {{ devopsStore.metrics?.disk_percent ?? 0 }}%</p>
      <p>Control: {{ devopsStore.controlResponse || "-" }}</p>
      <p>Open ports: {{ devopsStore.portResults.filter((p) => p.open).map((p) => p.port).join(", ") || "none" }}</p>
      <p :class="devopsStore.logReport?.anomalous_spike ? 'text-red-400 font-semibold' : ''">
        404={{ devopsStore.logReport?.total_404 ?? 0 }}, 500={{ devopsStore.logReport?.total_500 ?? 0 }}
      </p>
    </div>
  </aside>
</template>
