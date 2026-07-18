<script setup lang="ts">
import { ref } from "vue";
import { useAuthStore } from "../stores/auth";

const authStore = useAuthStore();
const email = ref("security.engineer@example.com");
const password = ref("ChangeMe123!");

async function login() {
  await authStore.login(email.value, password.value);
}
</script>

<template>
  <section class="flex min-h-screen items-center justify-center bg-devsec-bg px-4">
    <div class="w-full max-w-md space-y-4 rounded-xl border border-slate-700 bg-devsec-panel p-8">
      <h1 class="text-2xl font-bold text-slate-100">DevSec-Browser Access</h1>
      <p class="text-xs text-slate-400">Authenticate with Supabase before native modules can be used.</p>
      <input v-model="email" class="w-full rounded border border-slate-600 bg-slate-900 p-2 text-sm" placeholder="Email" />
      <input v-model="password" type="password" class="w-full rounded border border-slate-600 bg-slate-900 p-2 text-sm" placeholder="Password" />
      <button class="w-full rounded bg-devsec-accent p-2 text-sm font-semibold" @click="login">Unlock</button>
      <p v-if="authStore.error" class="text-xs text-red-400">{{ authStore.error }}</p>
    </div>
  </section>
</template>
