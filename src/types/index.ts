export interface BrowserTab {
  id: string;
  title: string;
  url: string;
  isIsolated: boolean;
}

export interface SslAudit {
  tls_version: string;
  cipher_suite: string;
  issuer: string;
  expiration_days: number;
  critical_warning: boolean;
}

export interface SecurityHeaderAudit {
  csp: boolean;
  hsts: boolean;
  x_frame_options: boolean;
  security_score: number;
}

export interface PortScanResult {
  port: number;
  open: boolean;
}

export interface CloudMetric {
  cpu_percent: number;
  ram_percent: number;
  disk_percent: number;
  collected_at: string;
}

export interface LogAnomalyReport {
  total_404: number;
  total_500: number;
  anomalous_spike: boolean;
}

export interface PayloadItem {
  category: string;
  payload: string;
}
