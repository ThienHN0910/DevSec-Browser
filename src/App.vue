<script setup lang="ts">
import { onMounted } from "vue";
import DashboardView from "./views/DashboardView.vue";
import LoginView from "./views/LoginView.vue";
import { useAuthStore } from "./stores/auth";

const authStore = useAuthStore();

onMounted(async () => {
  await authStore.hydrateSession();
});
</script>

<template>
  <div>
    <div v-if="authStore.loading" class="flex min-h-screen items-center justify-center text-sm text-slate-400">
      Initializing secure gatekeeper...
    </div>
    <LoginView v-else-if="!authStore.authenticated" />
    <DashboardView v-else />
  </div>
</template>
