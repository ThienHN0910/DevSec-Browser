<script setup lang="ts">
import { ref, watch } from "vue";
import { useBrowserStore } from "../stores/browser";

const browserStore = useBrowserStore();
const url = ref(browserStore.pendingUrl);
const showAudit = ref(false);

watch(
  () => browserStore.pendingUrl,
  (value) => {
    url.value = value;
  },
);

async function navigate() {
  const raw = url.value.trim();
  if (!raw) return;
  await browserStore.navigate(raw);
}

function toggleAudit() {
  showAudit.value = !showAudit.value;
}
</script>

<template>
  <div class="rounded-lg bg-devsec-panel p-2.5 shadow-lg relative">
    <div class="flex gap-2 items-center">
      <!-- Shield Icon button for Security Audits -->
      <button 
        class="rounded-md p-1.5 hover:bg-slate-700 transition relative flex items-center justify-center text-sm shrink-0"
        :class="browserStore.sslAudit?.critical_warning ? 'text-red-400 bg-red-950/20' : 'text-emerald-400 bg-emerald-950/20'"
        title="View Security Details"
        @click="toggleAudit"
      >
        🛡️
      </button>

      <!-- Navigation buttons -->
      <button
        class="rounded-md p-1.5 text-slate-400 hover:text-slate-200 hover:bg-slate-700 transition text-xs font-bold shrink-0"
        title="Back"
        @click="window.history.back()"
      >
        ←
      </button>

      <input
        v-model="url"
        class="w-full rounded-md border border-slate-600 bg-slate-900 px-3 py-1.5 text-sm font-mono text-slate-300 focus:outline-none focus:border-devsec-accent"
        placeholder="https://google.com"
        @keyup.enter="navigate"
      />
      <button 
        class="rounded-md bg-devsec-accent px-4 py-1.5 text-sm font-semibold text-white hover:opacity-90 transition shrink-0" 
        @click="navigate"
      >
        Go
      </button>
    </div>

    <!-- Floating security info popup -->
    <div 
      v-if="showAudit" 
      class="absolute left-3 top-full mt-2 z-50 w-80 rounded-lg border border-slate-700 bg-slate-950 p-3 shadow-2xl text-xs text-slate-300 space-y-2.5"
    >
      <div class="flex items-center justify-between border-b border-slate-800 pb-1.5">
        <span class="font-bold text-slate-200">🔐 Security Audit — {{ browserStore.pendingUrl }}</span>
        <button class="text-slate-500 hover:text-slate-300 font-bold" @click="showAudit = false">&times;</button>
      </div>

      <!-- TLS Section -->
      <div class="space-y-1">
        <p class="font-semibold text-slate-400 flex items-center gap-1">🔒 TLS Auditor</p>
        <div class="bg-slate-900/60 p-1.5 rounded font-mono text-[10px] space-y-0.5 border border-slate-800">
          <p class="truncate">{{ browserStore.sslAudit?.tls_version ?? "No scan yet" }}</p>
          <p class="truncate text-slate-400">{{ browserStore.sslAudit?.cipher_suite ?? "-" }}</p>
          <p class="text-slate-400">Issuer: {{ browserStore.sslAudit?.issuer ?? "-" }}</p>
          <p class="text-slate-400">Expires in: <span :class="(browserStore.sslAudit?.expiration_days ?? 99) < 30 ? 'text-red-400 font-bold' : 'text-emerald-400'">{{ browserStore.sslAudit?.expiration_days ?? "-" }} days</span></p>
          <p
            v-if="browserStore.sslAudit?.critical_warning"
            class="font-semibold text-red-400 mt-1 text-[9px] animate-pulse"
          >
            ⚠️ CRITICAL TLS WARNING
          </p>
        </div>
      </div>

      <!-- Headers Section -->
      <div class="space-y-1">
        <p class="font-semibold text-slate-400 flex items-center gap-1">📋 Security Headers</p>
        <div class="bg-slate-900/60 p-1.5 rounded text-[10px] space-y-1 border border-slate-800">
          <div class="flex justify-between">
            <span>Security Score:</span>
            <span 
              class="font-bold font-mono"
              :class="(browserStore.headerAudit?.security_score ?? 0) >= 70 ? 'text-emerald-400' : (browserStore.headerAudit?.security_score ?? 0) >= 40 ? 'text-yellow-400' : 'text-red-400'"
            >
              {{ browserStore.headerAudit?.security_score ?? 0 }}/100
            </span>
          </div>
          <div class="grid grid-cols-3 font-mono text-[9px] text-slate-400 border-t border-slate-800/40 pt-1 gap-1">
            <span :class="browserStore.headerAudit?.csp ? 'text-emerald-400' : 'text-red-400'">CSP: {{ browserStore.headerAudit?.csp ? "✓" : "✗" }}</span>
            <span :class="browserStore.headerAudit?.hsts ? 'text-emerald-400' : 'text-red-400'">HSTS: {{ browserStore.headerAudit?.hsts ? "✓" : "✗" }}</span>
            <span :class="browserStore.headerAudit?.x_frame_options ? 'text-emerald-400' : 'text-red-400'">XFO: {{ browserStore.headerAudit?.x_frame_options ? "✓" : "✗" }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
