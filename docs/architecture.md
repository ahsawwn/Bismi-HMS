# Architecture

Bismi Complex Hospital is a local multi-user Tauri v2 desktop app for a Pakistani hospital. React 18 renders the UI, Rust owns SQLite and authentication, and nothing leaves the machine. Money is stored as integer paisa (1/100 PKR) and displayed as `Rs 1,234.56`.

On first launch the app shows an administrator setup screen. Later launches require a username and password. Sessions live in Rust memory only, so restarting the app signs everyone out. Roles are `admin`, `manager`, and `cashier`; the backend enforces them on every command, not just in the UI:

| Action | Admin | Manager | Cashier |
| --- | :---: | :---: | :---: |
| View dashboard, visits, expenses, shifts, doctors | ✓ | ✓ | ✓ |
| Open a shift, record visits/charges/expenses | ✓ | ✓ | ✓ |
| Close a shift, generate reports | ✓ | ✓ | — |
| Manage doctors | ✓ | — | — |
| Manage users and roles | ✓ | — | — |

At least one active administrator is always required. Users cannot deactivate or demote themselves.

## Non-negotiable conventions

1. **Feature-first.** Business code lives in `src/features/<domain>/` with its own `components/`, `hooks/`, `api/`, and `schemas/`. Shared code in `src/shared/` must be domain-agnostic.
2. **One table implementation.** List pages only pass `columns`, `data`, and options to `src/shared/components/data-table/DataTable.tsx`. Never build another table.
3. **No raw `invoke()` in components.** Components call feature hooks; hooks call `<feature>/api/*.ts`; API modules call `invokeCommand<T>()` from `src/shared/lib/tauri.ts`.
4. **No SQL in commands or services.** The Rust flow is `command → service → repository → SQLite`. Raw SQL belongs only in `src-tauri/src/db/repositories/` (and the migration runner for schema DDL).
5. **No `useEffect` fetching.** TanStack Query owns all server state. Mutations invalidate query keys.
6. **Zod is the source of truth.** Validate every Tauri response in the feature `api/` layer; derive TypeScript types with `z.infer<>`.
7. **shadcn/ui primitives are the only button/input/dialog/table layer.** Business components compose primitives from `src/shared/components/ui/`.
8. **Strict TypeScript, no `any`, no `@ts-ignore`.**
9. **Money is integer paisa (1/100 PKR)** on both sides. Use `formatMoney(paise)` at display time; it renders Pakistani rupees as `Rs 1,234.56`.

## Request flow

```text
ExpensesPage
  └─ ExpenseTable (feature component)
      ├─ useExpenses / useCreateExpense / useDeleteExpense (TanStack Query)
      │   └─ features/expenses/api/expenseApi.ts (Zod parses responses)
      │       └─ shared/lib/tauri.ts :: invokeCommand<T>()
      │           └─ Tauri IPC
      └─ DataTable (shared, generic TanStack Table)
```

```text
Tauri command (src-tauri/src/commands/expenses.rs)
  └─ service (src-tauri/src/services/expense_service.rs) — validation
      └─ repository (src-tauri/src/db/repositories/expense_repo.rs) — raw SQL
          └─ rusqlite connection → %APPDATA%/bismi-complex-hospital/bismi.db
```

`AppState` carries the database path. Commands are thin adapters; services validate and open connections; repositories map SQLite rows into Serde models from `src-tauri/src/models/`. `AppError` serializes to `{ code, message }`, which the typed invoke wrapper normalizes before the API layer validates it.

## Database and migrations

- Schema is split across `001_init.sql`, `002_visits_shifts.sql`, and `003_users.sql`.
- `src-tauri/src/db/migrations.rs` runs migrations at startup using `PRAGMA user_version`.
- To change the schema, add the next numbered migration, include it in the migration module, and bump the current version. Never edit an applied migration.
- Passwords are Argon2id PHC strings in `users.password_hash`; the hash is skipped when serializing `User` to the frontend.
- The SQLite file is gitignored. It is created on first launch under `%APPDATA%/bismi-complex-hospital/bismi.db` on Windows (`~/.local/share/bismi-complex-hospital/bismi.db` on other platforms).

## Adding a new domain

1. Create `src/features/<domain>/{components,hooks,api,schemas}` plus a `<Domain>Page.tsx`.
2. Define Zod schemas first and export `z.infer<>` types.
3. Add `<domain>Api.ts` using `invokeCommand` and Zod parsing.
4. Add query/mutation hooks with a dedicated query-key object.
5. Build a `columns.tsx` and a thin table wrapper around `<DataTable />`.
6. On Rust: add a model, repository, service, command module, and register commands in `src-tauri/src/lib.rs`.
7. Add the route in `src/app/router.tsx` and a sidebar entry in `src/app/layouts/Sidebar.tsx`.

Until a domain is implemented, its page renders the shared `<EmptyState />` with “Coming soon”.

## v1 deferrals

- Editing patient information after a visit is created is intentionally out of scope. TODO: add a controlled patient-edit flow with an audit trail in a later version.
- Income remains a placeholder page; do not wire it to hospital money until its source is agreed.

## Styling

Tailwind CSS v4 is CSS-first: tokens and `@theme` live in `src/styles/globals.css`; there is no `tailwind.config.js`. shadcn/ui is configured through `components.json` (new-york, neutral, CSS variables). Dark mode uses the standard `.dark` class on a root element; the app defaults to light.
