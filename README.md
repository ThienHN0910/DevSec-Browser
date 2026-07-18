# DevSec-Browser

A security-focused web browser built with **Tauri v2 + Vue 3 + Rust** — combining everyday web browsing with integrated **Burp Suite–style** security testing tools.

---

## Features

### 🌐 Web Browser
- Multi-tab browsing with left sidebar tab manager (collapsible)
- URL bar with auto `https://` prefix
- Chrome-compatible User-Agent (avoids bot detection)
- Per-request HTTP proxy via Rust backend (`proxy_html` command)
- Navigation interception — link clicks routed through the proxy for traffic capture

### 🔒 Security Auditing
- **TLS/SSL Inspector** — certificate issuer, expiry countdown, cipher info (popover on 🛡️)
- **Security Header Scanner** — CSP, HSTS, X-Frame-Options score (0–100)
- Domain blocklist (doubleclick.net, Facebook Ads, etc.)

### 🛠️ Burp Suite–Style Tools (HTTP History & Repeater tab)
- **HTTP History** — auto-logs every request made through the browser proxy with full request/response headers and body
- **Request Repeater** — replay and modify any captured request, inspect raw responses

### 🔐 Secrets Vault
- AES-256-GCM encrypted key-value store (`store_secret` / `read_secret`)
- Master password–based encryption via SHA-256 key derivation

---

## Architecture

```
DevSec-Browser/
├── src/                        # Vue 3 frontend
│   ├── views/
│   │   └── DashboardView.vue   # Main layout: browser + tools tabs
│   ├── components/
│   │   ├── AddressBar.vue      # URL bar + 🛡️ security popover
│   │   ├── HttpHistorySidebar.vue
│   │   └── RepeaterSidebar.vue
│   └── stores/
│       └── browser.ts          # Pinia store: tabs, navigate, history
│
└── src-tauri/                  # Tauri v2 + Rust backend
    └── src/
        ├── lib.rs              # App entry, invoke_handler registration
        ├── application/
        │   └── commands.rs     # All Tauri commands (proxy_html, audit_ssl, etc.)
        ├── domain/
        │   └── entities.rs     # Data structs (HttpRecord, SslCert, etc.)
        └── infrastructure/
            ├── network.rs      # TLS audit, security header inspection
            ├── persistence.rs  # AppState (Mutex-guarded shared state)
            ├── crypto.rs       # AES-GCM encrypt/decrypt
            └── validation.rs   # Input sanitization
```

---

## How Browsing Works

1. User types a URL → `navigate()` in Pinia store is called
2. Store calls `invoke("proxy_html", { url })` → Rust backend
3. Rust fetches the page with `reqwest` (Chrome UA, invalid-cert bypass, gzip/deflate/brotli support)
4. Rust follows all HTTP redirects, uses **final URL** as `<base href>` 
5. Rust strips `meta-refresh` tags and injects a JS navigation-intercept script
6. HTML string is returned and rendered via iframe `srcdoc`
7. Every request is auto-logged to HTTP History
8. Security checks (TLS + headers) run in the background

---

## Tech Stack

| Layer | Technology |
|---|---|
| Frontend | Vue 3, Pinia, TypeScript, TailwindCSS |
| Desktop shell | Tauri v2 |
| Backend | Rust |
| HTTP client | reqwest (native-tls, gzip, deflate, brotli) |
| TLS inspection | native-tls + x509-parser |
| Encryption | AES-256-GCM (aes-gcm crate) |

---

## Development

```bash
# Install dependencies
npm install

# Run in dev mode (hot-reload frontend + Rust backend)
npm run tauri dev

# Build for production
npm run tauri build
```

**Requirements:** Node.js 18+, Rust (stable), Tauri v2 CLI

---

## Tauri Commands Reference

| Command | Description |
|---|---|
| `proxy_html(url)` | Fetch URL via Rust proxy, returns sanitized HTML |
| `audit_ssl(url)` | TLS certificate inspection |
| `inspect_headers(url)` | Security header audit (CSP/HSTS/XFO score) |
| `blocked_domain_check(domain)` | Check against blocklist |
| `get_http_history()` | Return all captured HTTP records |
| `clear_http_history()` | Clear HTTP history |
| `send_repeater_request(...)` | Replay a custom HTTP request |
| `store_secret(key, value, password)` | AES-encrypt and store a secret |
| `read_secret(key, password)` | Decrypt and return a secret |

---

## Project Status

> Active development. Core browsing + security tools functional.
> Known limitation: JavaScript-heavy SPAs (Google, etc.) may display partial content since sub-resources load directly from external HTTPS servers, not through the Rust proxy.
