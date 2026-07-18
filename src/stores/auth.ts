import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";
import { hasSupabaseConfig, supabase } from "../apis/supabase";

interface AuthState {
  loading: boolean;
  authenticated: boolean;
  token: string;
  error: string;
}

export const useAuthStore = defineStore("auth", {
  state: (): AuthState => ({
    loading: true,
    authenticated: false,
    token: "",
    error: "",
  }),
  actions: {
    async hydrateSession() {
      this.loading = true;
      this.error = "";

      if (!hasSupabaseConfig || !supabase) {
        this.loading = false;
        return;
      }

      const { data, error } = await supabase.auth.getSession();
      if (error || !data.session?.access_token) {
        this.loading = false;
        return;
      }

      const token = data.session.access_token;
      const verified = await invoke<boolean>("verify_session", { sessionToken: token });
      this.authenticated = verified;
      this.token = verified ? token : "";
      this.loading = false;
    },
    async login(email: string, password: string) {
      this.error = "";
      this.loading = true;

      if (!hasSupabaseConfig || !supabase) {
        const mockToken = `${email}-${Date.now()}-session-token`;
        this.authenticated = await invoke<boolean>("verify_session", { sessionToken: mockToken });
        this.token = mockToken;
        this.loading = false;
        return;
      }

      const { data, error } = await supabase.auth.signInWithPassword({ email, password });
      if (error || !data.session?.access_token) {
        this.error = error?.message ?? "Authentication failed";
        this.authenticated = false;
        this.loading = false;
        return;
      }

      const token = data.session.access_token;
      const verified = await invoke<boolean>("verify_session", { sessionToken: token });
      this.authenticated = verified;
      this.token = verified ? token : "";
      this.error = verified ? "" : "Session verification failed";
      this.loading = false;
    },
    async logout() {
      if (supabase) {
        await supabase.auth.signOut();
      }
      this.authenticated = false;
      this.token = "";
    },
  },
});
