import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";
import type { CloudMetric, LogAnomalyReport, PortScanResult } from "../types";

interface DevOpsState {
  portResults: PortScanResult[];
  metrics: CloudMetric | null;
  controlResponse: string;
  logReport: LogAnomalyReport | null;
}

export const useDevopsStore = defineStore("devops", {
  state: (): DevOpsState => ({
    portResults: [],
    metrics: null,
    controlResponse: "",
    logReport: null,
  }),
  actions: {
    async runPortScan(host: string) {
      this.portResults = await invoke<PortScanResult[]>("scan_ports", { host });
    },
    async refreshMetrics() {
      this.metrics = await invoke<CloudMetric>("cloud_metrics");
    },
    async controlService(service: string, action: string) {
      this.controlResponse = await invoke<string>("control_service", { service, action });
    },
    async analyzeLogs(logBlob: string) {
      this.logReport = await invoke<LogAnomalyReport>("analyze_nginx_logs", { logBlob });
    },
  },
});
