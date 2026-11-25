# Bismi Complex Hospital

Lightweight desktop app for daily hospital income, expenses, and patient visit records. Built with Tauri v2, React 18, TypeScript, Tailwind CSS v4, shadcn/ui, TanStack Query/Table, Zod, and SQLite. Everything runs locally; there is no account, network service, or cloud sync.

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
