export interface BrowserTab {
  id: string;
  title: string;
  url: string;
  isIsolated: boolean;
  htmlContent?: string;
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

export interface HttpRecord {
  id: string;
  timestamp: string;
  method: string;
  url: string;
  request_headers: Record<string, string>;
  request_body: string;
  status: number;
  response_headers: Record<string, string>;
  response_body: string;
}

export interface RepeaterResponse {
  status: number;
  headers: Record<string, string>;
  body: string;
}
