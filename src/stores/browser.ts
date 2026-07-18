import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";
import type { BrowserTab, SecurityHeaderAudit, SslAudit, HttpRecord } from "../types";

interface BrowserState {
  tabs: BrowserTab[];
  activeTabId: string;
  pendingUrl: string;
  sslAudit: SslAudit | null;
  headerAudit: SecurityHeaderAudit | null;
  httpHistory: HttpRecord[];
  selectedHistoryItem: HttpRecord | null;
}

export const useBrowserStore = defineStore("browser", {
  state: (): BrowserState => ({
    tabs: [{ id: "tab-1", title: "New Tab", url: "https://google.com", isIsolated: true }],
    activeTabId: "tab-1",
    pendingUrl: "https://google.com",
    sslAudit: null,
    headerAudit: null,
    httpHistory: [],
    selectedHistoryItem: null,
  }),
  getters: {
    activeTab: (state) => state.tabs.find((t) => t.id === state.activeTabId) ?? state.tabs[0],
  },
  actions: {
    async addTab(url: string) {
      let targetUrl = url.trim() || "https://google.com";
      if (!targetUrl.startsWith("http://") && !targetUrl.startsWith("https://"))
        targetUrl = "https://" + targetUrl;

      const id = `tab-${Date.now()}`;
      let title = "New Tab";
      try { title = new URL(targetUrl).hostname; } catch {}

      this.tabs.push({ id, title, url: targetUrl, isIsolated: true });
      this.activeTabId = id;
      await this.navigate(targetUrl);
    },

    setActiveTab(tabId: string) {
      this.activeTabId = tabId;
      this.pendingUrl = this.activeTab?.url ?? this.pendingUrl;
    },

    async navigate(url: string) {
      if (!this.activeTab) return;

      let targetUrl = url.trim();
      if (!targetUrl) return;
      if (!targetUrl.startsWith("http://") && !targetUrl.startsWith("https://"))
        targetUrl = "https://" + targetUrl;

      // Check blocked domains
      try {
        const hostname = new URL(targetUrl).hostname;
        const isBlocked = await invoke<boolean>("blocked_domain_check", { domain: hostname });
        if (isBlocked) { alert(`Blocked: ${hostname}`); return; }
      } catch {}

      this.activeTab.url = targetUrl;
      this.pendingUrl = targetUrl;
      try { this.activeTab.title = new URL(targetUrl).hostname; } catch {}
      
      try {
        await invoke("browser_navigate", { url: targetUrl });
      } catch (err) {
        console.error("Failed to navigate native webview:", err);
      }

      this.runSecurityChecks(targetUrl).catch(() => undefined);
      setTimeout(() => this.refreshHistory().catch(() => undefined), 600);
    },

    async runSecurityChecks(url: string) {
      try { this.sslAudit = await invoke<SslAudit>("audit_ssl", { url }); } catch (err) {
        this.sslAudit = { tls_version: "Failed", cipher_suite: String(err), issuer: "Error", expiration_days: -1, critical_warning: true };
      }
      try { this.headerAudit = await invoke<SecurityHeaderAudit>("inspect_headers", { url }); } catch {
        this.headerAudit = { csp: false, hsts: false, x_frame_options: false, security_score: 0 };
      }
    },

    async refreshHistory() {
      try { this.httpHistory = await invoke<HttpRecord[]>("get_http_history"); } catch {}
    },

    async clearHistory() {
      try { await invoke("clear_http_history"); this.httpHistory = []; this.selectedHistoryItem = null; } catch {}
    },

    async closeTab(tabId: string) {
      const idx = this.tabs.findIndex((t) => t.id === tabId);
      if (idx === -1) return;
      if (this.activeTabId === tabId && this.tabs.length > 1) {
        const newIdx = idx === 0 ? 1 : idx - 1;
        this.activeTabId = this.tabs[newIdx].id;
        this.pendingUrl = this.tabs[newIdx].url;
      }
      this.tabs.splice(idx, 1);
      if (this.tabs.length === 0) await this.addTab("https://google.com");
    },
  },
});
