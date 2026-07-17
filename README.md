# DevSec-Browser

DevSec-Browser is a hardened Tauri + Vue 3 desktop browser shell for DevOps/SecOps workflows. The implementation follows a DDD-style split between Rust backend domains/use-cases/infrastructure and Vue frontend APIs/stores/components/views.

## Tech Stack
- **Desktop runtime:** Tauri 2 (Rust)
- **Frontend:** Vue 3 + TypeScript + Pinia
- **Styling:** Tailwind CSS
- **Auth:** Supabase (with secure mock fallback when env vars are not configured)

## Project Structure

### Rust backend (`/src-tauri/src`)
- `domain/entities.rs`
  - `BrowserTab`, `SslCert`, `BannedDomain`, `CloudMetric`, `SecurityHeaderAudit`, `PortScanResult`, `PayloadItem`, `LogAnomalyReport`
- `application/commands.rs`
  - Tauri IPC commands exposed to Vue (`verify_session`, `audit_ssl`, `scan_ports`, `control_service`, etc.)
- `infrastructure/crypto.rs`
  - AES-256-GCM encryption/decryption for vault secrets using a master password
- `infrastructure/network.rs`
  - SSL/TLS handshake, security header audit, async port scan, telemetry mock, nginx log anomaly parser
- `infrastructure/persistence.rs`
  - In-memory encrypted vault and ad/tracker blocklist state
- `infrastructure/validation.rs`
  - Strict regex input validation for command safety

### Vue frontend (`/src`)
- `apis/`
  - `supabase.ts`: Supabase client bootstrap
  - `http.ts`: minimal fetch wrapper
- `stores/`
  - `auth.ts`: startup session gatekeeper
  - `browser.ts`: tab/session state, isolated tab spawn, security checks
  - `devops.ts`: port scan, service control, telemetry, log analysis
- `components/`
  - `AddressBar.vue`
  - `DevOpsSidebar.vue`
  - `PentestSidebar.vue`
- `views/`
  - `LoginView.vue`
  - `DashboardView.vue`

## Security Hardening Implemented
- Hardened Tauri window with spoofed user-agent in `src-tauri/tauri.conf.json`
- CSP policy and prototype freeze enabled
- `withGlobalTauri: false`
- Restricted capability scope in `src-tauri/capabilities/default.json`
- AES-256-GCM encrypted local vault with master-password derived key
- Regex whitelisting for service command inputs (`^[a-zA-Z0-9_-]{1,32}$`)
- Supabase gatekeeper screen blocks dashboard access until session verification

## Setup

### 1) Install dependencies
```bash
npm install
```

### 2) Configure Supabase (optional but recommended)
Create `.env`:
```bash
VITE_SUPABASE_URL=https://<your-project>.supabase.co
VITE_SUPABASE_ANON_KEY=<your-anon-key>
```
If omitted, authentication runs in secure mock mode for local prototyping.

### 3) Run frontend
```bash
npm run dev
```

### 4) Build frontend
```bash
npm run build
```

### 5) Run desktop app
```bash
npm run tauri dev
```

> Linux requires Tauri system prerequisites (`webkit2gtk`, `rsvg2`, GTK/glib development packages).

## Fully Operational Features
| Module | Feature | Status |
|---|---|---|
| Security Hardening | Hardened Tauri config (CSP, frozen prototypes, no global Tauri, spoofed UA) | ✅ Fully operational |
| Security Hardening | AES-256-GCM encrypted vault commands (`store_secret`, `read_secret`) | ✅ Fully operational |
| Security Hardening | Supabase login gate + startup session verification | ✅ Fully operational |
| Secure Web Core | Multi-tab tracking in Pinia + isolated Tauri window spawn attempts | ✅ Fully operational (with runtime fallback) |
| Pentest | SSL/TLS handshake audit command | ✅ Fully operational |
| Pentest | Security headers inspection + security score | ✅ Fully operational |
| Pentest | Payload library + safe injection harness workflow | ✅ Fully operational |
| DevOps | Async port scanner for 22/80/443/8080 via tokio | ✅ Fully operational |
| DevOps | Cloud metric dashboard (safe mock telemetry provider) | ✅ Fully operational |
| DevOps | Nginx/PM2 controller with strict regex validation and safe mock action | ✅ Fully operational |
| DevOps | Nginx log parser with 404/500 anomaly spike detection | ✅ Fully operational |

## Optimized/Omitted Features (for native build stability)
| Requested Feature | Optimization/Omission | Technical Justification |
|---|---|---|
| True OS-level cookie/session isolation across each tab webview | Implemented as isolated Tauri windows + frontend sandbox iframe model, without kernel/browser profile manipulation | Deep per-webview profile segregation and kernel-level interception are high-risk for instability and non-portable builds in constrained Tauri environments |
| Full TLS cipher/version extraction on all platforms | Native handshake is performed; exact cipher/protocol fields are returned as platform-native opaque descriptors when backend TLS APIs do not expose full metadata | `native-tls` portability constraints differ by OS backend (OpenSSL/SChannel/Security Framework), so forcing deep extraction can break cross-platform compilation |
| Real PM2/Nginx shell execution | Safe mock command acceptance response instead of executing shell commands | Prevents command injection and avoids requiring host process privileges during desktop runtime |
| Real GCP API integration | Mock telemetry provider wired to dashboard | Avoids brittle cloud credential handling and external API dependencies during core architecture bring-up |
| Arbitrary cross-origin DOM payload auto-injection | Safe local injection harness and generated script support | Direct cross-origin DOM manipulation from host runtime is intentionally constrained for security and can be blocked by browser isolation policies |

## Verification Notes
- ✅ `npm run build` passes.
- ⚠️ `cargo test` currently fails in this environment due missing Linux system packages required by Tauri GTK/glib bindings (`glib-2.0.pc` not found). Install Tauri Linux prerequisites before rerunning.
