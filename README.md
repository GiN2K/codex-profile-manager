# Codex Profile Manager

Codex Profile Manager is a local-only desktop app for managing multiple OpenAI Codex ChatGPT-login profiles. Each profile gets its own isolated `CODEX_HOME`, so you can manually choose which profile to log in, inspect, and launch.

This tool is a local profile manager. It does not automatically rotate accounts, does not bypass limits, and does not share credentials. Usage data is best-effort and based on the current Codex client behavior, which may change.

## What It Does

- Creates and manages 3+ local Codex profiles.
- Stores each profile under the app data directory in `profiles/<profile-id>/codex-home`.
- Forces file-based Codex auth with `cli_auth_credentials_store = "file"` in each profile `config.toml`.
- Runs `codex login`, `codex login --device-auth`, and `codex login status` with the selected profile's `CODEX_HOME`.
- Launches Codex in an external terminal with the selected profile's `CODEX_HOME`.
- Fetches usage/rate-limit data as a best-effort internal Codex-compatible call.
- Keeps all profile data local. There is no cloud backend, telemetry, or external analytics.

## What It Does Not Do

- It does not automatically rotate accounts.
- It does not silently switch accounts when limits are reached.
- It does not bypass or circumvent usage limits.
- It does not scrape browser dashboards.
- It does not upload `auth.json` or display access tokens.
- It does not overwrite `~/.codex` by default.

## Security Warning

`auth.json` contains access tokens and must be treated like a password. The app never displays `auth.json`, never logs tokens, and only reads the token to call OpenAI/Codex usage endpoints when you manually refresh usage. Tokens are redacted from backend errors.

Do not commit generated profile state. `.gitignore` excludes `auth.json`, profile folders, logs, caches, and local state.

## How CODEX_HOME Profiles Work

Codex stores local state under `CODEX_HOME`; the default is usually `~/.codex`. Common files include `config.toml`, `auth.json` when file-based auth is enabled, `history.jsonl`, logs, and caches.

This app creates a separate `CODEX_HOME` per profile:

```text
<app-data-dir>/
  profiles/
    <profile-id>/
      codex-home/
        config.toml
        auth.json
  profiles.json
  settings.json
```

When you click “Launch Codex”, the app opens an external terminal command like:

```bash
CODEX_HOME="<profile-codex-home>" codex
```

On Windows PowerShell:

```powershell
$env:CODEX_HOME="<profile-codex-home>"; codex
```

## Usage Data

Usage data is best-effort and internal. The implementation follows current Codex client behavior around `get_rate_limits_many`, `RateLimitSnapshot`, `/api/codex/usage`, and `/backend-api/wham/usage`. These endpoints may change without notice.

Endpoint modes:

- `auto`: try `/api/codex/usage`, then `/backend-api/wham/usage`.
- `api-codex-usage`: only try `/api/codex/usage`.
- `backend-wham-usage`: only try `/backend-api/wham/usage`.

If token extraction fails, log in again. If the endpoint returns `401` or `403`, the UI reports that the session expired or is unauthorized. If the response shape changes, enable raw JSON in settings for debugging.

## Development Setup

Prerequisites:

- Node.js and npm.
- Rust toolchain with Cargo.
- Platform prerequisites for Tauri v2.
- Codex CLI installed and available as `codex`, or configure the binary path in Settings.

Install dependencies:

```bash
npm install
```

Run the frontend only:

```bash
npm run dev
```

Run the Tauri app:

```bash
npm run tauri:dev
```

## Build

Build frontend assets:

```bash
npm run build
```

Build native desktop app:

```bash
npm run tauri:build
```

Builds are platform-specific. Build on macOS for macOS artifacts and on Windows for Windows artifacts.

## Tests

Frontend typecheck/build:

```bash
npm run build
```

Rust tests:

```bash
cd src-tauri
cargo test
```

Rust tests cover profile JSON round-tripping, `config.toml` auth storage creation, token redaction, token extraction, usage normalization, example response parsing, percentage clamping, and reset timestamp conversion.

## Troubleshooting

- `codex` binary not found: open Settings and set the full path to the Codex binary.
- Login status fails: make sure the selected profile has completed `codex login` or `codex login --device-auth`, then click “Check status”.
- Usage unavailable: usage endpoints are internal and best-effort; they may be temporarily unavailable or changed.
- Session expired: click Login for that profile, complete auth, then refresh usage again.
- Windows terminal launch issues: copy the displayed PowerShell command and run it manually.
- macOS terminal launch issues: copy the displayed `CODEX_HOME="..." codex` command and run it manually.
