<script setup lang="ts">
import { ref, watch } from "vue";
import { useBrowserStore } from "../stores/browser";

const browserStore = useBrowserStore();
const url = ref(browserStore.pendingUrl);

watch(
  () => browserStore.pendingUrl,
  (value) => {
    url.value = value;
  },
);

async function navigate() {
  if (!url.value.startsWith("http")) {
    return;
  }
  await browserStore.navigate(url.value);
}
</script>

<template>
  <div class="rounded-lg bg-devsec-panel p-4 shadow-lg">
    <div class="flex gap-2">
      <input
        v-model="url"
        class="w-full rounded-md border border-slate-600 bg-slate-900 px-3 py-2 text-sm"
        placeholder="https://target-app.example"
      />
      <button class="rounded-md bg-devsec-accent px-4 py-2 text-sm font-semibold" @click="navigate">Go</button>
    </div>

    <div class="mt-3 grid grid-cols-1 gap-2 text-xs md:grid-cols-2">
      <div class="rounded bg-slate-900 p-2">
        <p class="font-semibold">TLS Auditor</p>
        <p>{{ browserStore.sslAudit?.tls_version ?? "No scan yet" }}</p>
        <p>{{ browserStore.sslAudit?.cipher_suite ?? "-" }}</p>
        <p
          v-if="browserStore.sslAudit?.critical_warning"
          class="font-semibold text-red-400"
        >
          CRITICAL WARNING
        </p>
      </div>
      <div class="rounded bg-slate-900 p-2">
        <p class="font-semibold">Security Headers</p>
        <p>Score: {{ browserStore.headerAudit?.security_score ?? 0 }}/100</p>
        <p>CSP/HSTS/XFO: {{ browserStore.headerAudit?.csp ? "Y" : "N" }}/{{ browserStore.headerAudit?.hsts ? "Y" : "N" }}/{{ browserStore.headerAudit?.x_frame_options ? "Y" : "N" }}</p>
      </div>
    </div>
  </div>
</template>
