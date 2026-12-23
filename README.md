# Bismi Complex Hospital

Lightweight hospital app for daily income, expenses, patient visits, lab work, pharmacy, and IPD. Built with Tauri v2, React 18, TypeScript, Tailwind CSS v4, shadcn/ui, TanStack Query/Table, Zod, and SQLite. It runs as a desktop app or as one shared LAN server for desktops and phone browsers; there is no cloud sync.

Source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE) — free to use, study, modify, and share for any noncommercial purpose. Commercial use requires separate permission from the copyright holder.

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

For a multi-device hospital, the **owner laptop is the host**: its database is the single source of truth. Reception and lab desktops can connect to it with the **LAN connection** control in the sidebar/mobile menu, and phone users open the host address in a browser. All clients then share one user/session table and one dataset.

## Sharing on a LAN

1. Install and open the app on the owner laptop. It serves the SPA and API on `0.0.0.0:3777` by default.
2. Find that laptop's LAN IP (`ipconfig` on Windows) and allow inbound TCP port `3777` through its firewall.
3. On reception/lab desktops, open **LAN connection**, enter `http://OWNER-IP:3777`, test it, save, and reload. Leave it blank only for a standalone local database.
4. On phones, browse `http://OWNER-IP:3777/login` (or `/queue-display` for the waiting-room screen). Browser clients use the same origin automatically.
5. Keep one host running. Backups and restores must be done on the host because they replace the host database file.

SQLite runs in WAL mode with a longer busy timeout, and the busy screens refetch on focus/reconnect so changes made on another machine appear quickly. Use this only on a trusted, isolated LAN — plain HTTP bearer tokens must never be exposed to the internet.

Money is stored as integer paise to avoid floating-point rounding. The Expenses page can list, add, filter, sort, and delete expenses. Other navigation items show placeholders until their vertical slices are built.

## Project layout

```text
src/app/             app shell, layouts, router, providers
src/features/        domain-owned components/hooks/api/schemas
src/shared/          domain-agnostic UI, DataTable, lib, schemas
src-tauri/src/       commands → services → repositories → SQLite
docs/architecture.md conventions for future features
```

See `docs/architecture.md` before adding a feature.

## Git conventions

Commits use Conventional Commits scoped by layer or feature, for example `feat(db): add expense repository` or `feat(expenses): wire tanstack query hook`. Never commit `*.db`, build output, or `src-tauri/target/`.

## License

[PolyForm Noncommercial License 1.0.0](LICENSE). You may use, study, modify, and share this software for any noncommercial purpose at no cost. Commercial use (selling it, running it as a paid service, deploying it inside a for-profit business's operations, etc.) is not permitted under this license — contact the copyright holder for a commercial license.
