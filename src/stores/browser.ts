import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { BrowserTab, SecurityHeaderAudit, SslAudit } from "../types";

interface BrowserState {
  tabs: BrowserTab[];
  activeTabId: string;
  pendingUrl: string;
  sslAudit: SslAudit | null;
  headerAudit: SecurityHeaderAudit | null;
  payloadToInject: string;
}

export const useBrowserStore = defineStore("browser", {
  state: (): BrowserState => ({
    tabs: [{ id: "tab-1", title: "Home", url: "https://example.com", isIsolated: true }],
    activeTabId: "tab-1",
    pendingUrl: "https://example.com",
    sslAudit: null,
    headerAudit: null,
    payloadToInject: "",
  }),
  getters: {
    activeTab: (state) => state.tabs.find((tab) => tab.id === state.activeTabId) ?? state.tabs[0],
  },
  actions: {
    async addTab(url: string) {
      const id = `tab-${Date.now()}`;
      let title = "New Tab";
      try {
        title = new URL(url).hostname;
      } catch {
        // keep fallback title for invalid urls
      }
      this.tabs.push({
        id,
        title,
        url,
        isIsolated: true,
      });
      this.activeTabId = id;

      try {
        const label = `isolated-${id}`;
        const window = new WebviewWindow(label, {
          title: `Isolated Tab ${id}`,
          url,
          userAgent: "DevSec-Browser/1.0 Hardened",
        });
        window.once("tauri://created", () => undefined);
      } catch {
        // Non-fatal: unsupported or blocked in current runtime.
      }
    },
    setActiveTab(tabId: string) {
      this.activeTabId = tabId;
      this.pendingUrl = this.activeTab?.url ?? this.pendingUrl;
    },
    async navigate(url: string) {
      if (!this.activeTab) {
        return;
      }
      this.activeTab.url = url;
      this.pendingUrl = url;
      await this.runSecurityChecks(url);
    },
    async runSecurityChecks(url: string) {
      this.sslAudit = await invoke<SslAudit>("audit_ssl", { url });
      this.headerAudit = await invoke<SecurityHeaderAudit>("inspect_headers", { url });
    },
    async setPayload(payload: string) {
      this.payloadToInject = payload;
      await invoke<string>("payload_injection_script", { payload });
    },
  },
});
