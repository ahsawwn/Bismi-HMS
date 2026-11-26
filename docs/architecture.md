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

### Additional absolute rules (19-28)

19. One `daily_record` per `business_date`, enforced by a UNIQUE constraint. It is auto-created in `draft` status the first time it is opened for a date. `finalized` days are locked.
20. All money math uses integer paisa. `opening_balance_paise + total_income_paise - total_expense_paise - total_payroll_paise = closing_balance_paise` must always hold; the service asserts it (panic in debug, `AppError::InvariantViolated` in release).
21. `opening_balance_paise` comes from the previous day's `closing_balance_paise` when a record exists, otherwise from the sum of `opening_cash_paise` across that date's shifts, otherwise 0.
22. `total_income_paise` counts only paid visit charges (`paid_method IN ('cash','card','online')`) for shifts on that business date, plus every `incomes` row received on that date. Unpaid charges are receivables and are never income.
23. `total_expense_paise` is the sum of `expenses.amount_paise` where `spent_on = business_date`.
24. `total_payroll_paise` is the sum of `salary_payments.amount_paise` where `paid_on = business_date`.
25. Finalizing a day requires all shifts for that date to be closed; otherwise return `OPEN_SHIFTS_EXIST` with the offending IDs. Reopening is allowed but records `reopened_at` and `reopened_reason`.
26. Payroll is one payment per staff member per `YYYY-MM`; duplicates are rejected in the service with `PAYMENT_ALREADY_EXISTS` so the error message is useful.
27. Staff are deactivated, never hard-deleted, exactly like doctors.
28. Daily-record totals are frozen at finalization. Late entries require an explicit reopen, edit, and re-finalize; finalized rows are never silently recomputed.

### Additional absolute rules (29-37)

29. Patients are de-duplicated by phone when a phone is present. A new name with an existing phone reuses that patient; the same name without a phone creates a new patient. Visits must use the patient picker — no free-text patient names on new visits.
30. `visits.patient_id` is nullable only for legacy backfill. Backfill matches by phone when present, otherwise by `(name, gender, age)`. Legacy `patient_name`, `patient_phone`, `patient_age` and `patient_gender` columns stay for compatibility; new code reads the patient record.
31. Prescriptions, lab orders and pharmacy sales to a visit are tied to that visit. Walk-in pharmacy sales are allowed without a visit but create an `incomes` row, never a `visit_charge`.
32. Creating a lab order creates one unpaid `visit_charge` per test, using the catalog price and category `lab`. Clinical records and billing are decoupled: editing or deleting the charge never edits or deletes the lab order, and cancelling an order leaves its charges for manual cleanup.
33. A pharmacy sale to a visit creates one consolidated `pharmacy` charge; a walk-in sale creates one `pharmacy-walk-in` income row. A pharmacy purchase creates one `[Pharmacy]` `supplies` expense row. Stock is checked and decremented inside one transaction with a conditional `UPDATE`, so concurrent last-unit sales cannot both succeed.
34. Invoice numbers are assigned exactly once when a visit becomes `completed`, in the same transaction as the status change. Format is `{prefix}-{YYYYMMDD}-{seq:04}`; prefix comes from settings (default `BCH`), the sequence resets daily, and existing numbers are never reissued.
35. Backup is mandatory. `VACUUM INTO` produces a consistent snapshot named `bismi-backup-{YYYYMMDD-HHmmss}.db` in a user-chosen folder. Restore validates the source SQLite schema, writes a `pre-restore-{YYYYMMDD-HHmmss}.db` safety backup first, then atomically replaces the live DB and reports the safety backup path.
36. Only high-stakes events are written to `audit_log`: shift open/close, day finalize/reopen, invoice issue, staff/doctor deactivate, settings change, and backup/restore. Routine CRUD is not audited.
37. All earlier invariants survive unchanged, including integer paisa, one open shift, daily-record math, finalized-day freeze, PDF generation in Rust, feature-first folders, Zod at the API layer, and no SQL outside repositories/migrations.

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

- Schema is split across `001_init.sql`, `002_visits_shifts.sql`, `003_users.sql`, `003_staff_payroll_daily.sql` (runs as version 4) and `004_clinical_layer.sql` (runs as version 5).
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

- Inpatient admission, beds and wards: deferred. Bismi is OPD-centric.
- Appointments and scheduling: deferred. Visits remain walk-in based.
- Recurring income: deferred. Misc income and pharmacy walk-in sales are one-off receipts.
- Insurance claims and external messaging (SMS, WhatsApp, email): deferred.
- Inventory outside pharmacy: deferred. Labs are order-only and do not track consumables.
- TODO: payroll is one payment per staff per month. If instalments are ever allowed, the payslip builder and `(staff_id, month)` uniqueness rule must be revisited.

## Styling

Tailwind CSS v4 is CSS-first: tokens and `@theme` live in `src/styles/globals.css`; there is no `tailwind.config.js`. shadcn/ui is configured through `components.json` (new-york, neutral, CSS variables). Dark mode uses the standard `.dark` class on a root element; the app defaults to light.
