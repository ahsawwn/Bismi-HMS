# Bismi Complex Hospital

A real hospital management system, built for a real hospital in Pakistan — front desk, clinical
desk, lab, pharmacy, IPD wards, and finance, all in one app. It runs as a desktop app (Windows,
with an embedded server) and doubles as a LAN server so reception PCs and staff phones can share
the same data without any cloud dependency.

[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![React 18](https://img.shields.io/badge/React-18-61DAFB?logo=react&logoColor=white)](https://react.dev)
[![Rust](https://img.shields.io/badge/Rust-stable-DE6A3E?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-strict-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Flutter](https://img.shields.io/badge/Flutter-staff%20app-02569B?logo=flutter&logoColor=white)](https://flutter.dev)
[![License: PolyForm Noncommercial](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

## Download

Prebuilt Windows installers and Android APKs are published on the
[Releases page](https://github.com/ahsawwn/Bismi-HMS/releases/latest) — no build tools required
to just run the app.

## What it does

- **Front desk** — patient registration, visit creation, token queue, home visits, appointment-free walk-ins
- **Clinical** — doctor queue and consultation workspace, prescriptions, OPD vitals, lab ordering, IPD admit/discharge
- **Lab** — order intake, result entry, walk-in receipts, sample tubes, external/referral tests, prior-result history
- **Pharmacy** — stock and movements, low-stock alerts, emergency trolley, night pharmacy
- **IPD / wards** — beds, nursing vitals and notes, IV orders, blood bank, OT booking and checklist, gynec/OB
- **Finance** — invoices, income, expenses, payroll, daily day-book, patient billing and statements, reports
- **Operations** — shift open/pause/close with recovery, staff tasks, chat, QR attendance, notifications, document library
- **Admin** — users, roles and permissions, audit trail, backups, PDF template studio, LAN/server settings

One React single-page app serves every role on desktop and in the browser; a separate Flutter app
gives doctors, lab staff, nurses, cleaners, and reception a native phone experience against the
same backend.

## Tech stack

Tauri v2 wraps a React 18 + TypeScript SPA and embeds an Axum HTTP server, so the same backend
serves the desktop window and the LAN. Data lives in SQLite. UI is Tailwind v4 + shadcn/ui with
TanStack Query/Table and Zod-validated API calls. PDFs are generated in Rust with `printpdf` (plus
an opt-in pdfme-based Template Studio for custom layouts). The phone app is Flutter, talking to
the same HTTP endpoints as the desktop SPA.

## Prerequisites

- Node.js 20.19+ and pnpm 10+
- Rust (stable) via [rustup](https://rustup.rs/)
- Tauri v2 system prerequisites for your OS ([guide](https://v2.tauri.app/start/prerequisites/))
  - Windows: Visual Studio Build Tools with the C++ workload and WebView2 Runtime

## Install

```powershell
pnpm install
```

pnpm 12+ requires the `esbuild` build script allowlist, which is committed in `pnpm-workspace.yaml`.

## Run

```powershell
pnpm tauri dev
```

This starts Vite on port 1420 and opens the desktop window.

Useful commands:

```powershell
pnpm dev                         # frontend only, in a browser
pnpm build                       # strict typecheck + production frontend bundle
cargo check --manifest-path src-tauri/Cargo.toml
pnpm tauri build                 # production desktop installer
```

## Where data lives

On first launch the app creates its database and applies migrations automatically:

- Windows: `%APPDATA%\bismi-complex-hospital\bismi.db`
- Other platforms: `~/.local/share/bismi-complex-hospital/bismi.db`

For a multi-device hospital, the **owner laptop is the host**: its database is the single source
of truth. Reception and lab desktops can connect to it with the **LAN connection** control in the
sidebar/mobile menu, and phone users open the host address in a browser. All clients then share
one user/session table and one dataset.

## Sharing on a LAN

1. Install and open the app on the owner laptop. It serves the SPA and API on `0.0.0.0:3777` by default.
2. Find that laptop's LAN IP (`ipconfig` on Windows) and allow inbound TCP port `3777` through its firewall.
3. On reception/lab desktops, open **LAN connection**, enter `http://OWNER-IP:3777`, test it, save, and reload. Leave it blank only for a standalone local database.
4. On phones, browse `http://OWNER-IP:3777/login` (or `/queue-display` for the waiting-room screen). Browser clients use the same origin automatically.
5. Keep one host running. Backups and restores must be done on the host because they replace the host database file.

SQLite runs in WAL mode with a longer busy timeout, and the busy screens refetch on focus/reconnect
so changes made on another machine appear quickly. Use this only on a trusted, isolated LAN — plain
HTTP bearer tokens must never be exposed to the internet.

Money is stored as integer paise everywhere to avoid floating-point rounding.

## Project layout

```text
src/app/             app shell, layouts, router, providers
src/features/        domain-owned components/hooks/api/schemas
src/shared/          domain-agnostic UI, DataTable, lib, schemas
src-tauri/src/       commands → services → repositories → SQLite
flutter-app/lib/     staff phone app (same feature-first pattern)
docs/architecture.md full system design and conventions
```

See [`docs/architecture.md`](docs/architecture.md) before adding a feature, and
[`docs/pitfalls.md`](docs/pitfalls.md) for the hard-won lessons behind the invariants.

## Git conventions

Commits use Conventional Commits scoped by layer or feature, for example `feat(db): add expense repository` or `feat(expenses): wire tanstack query hook`. Never commit `*.db`, build output, or `src-tauri/target/`.

## License

[PolyForm Noncommercial License 1.0.0](LICENSE). You may use, study, modify, and share this
software for any noncommercial purpose at no cost. Commercial use (selling it, running it as a
paid service, deploying it inside a for-profit business's operations, etc.) is not permitted
under this license — contact the copyright holder for a commercial license.

## Author

Built and maintained by [Ahsan](https://github.com/ahsawwn).
