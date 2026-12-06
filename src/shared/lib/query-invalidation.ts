import type { QueryClient } from "@tanstack/react-query";

/**
 * Query roots that can go stale when a money row, visit state or shift state changes.
 * Kept as root keys so a mutation never has to know every dependent feature's key factory.
 */
const FINANCIAL_VIEW_QUERY_KEYS = [
  ["queue"],
  ["visits"],
  ["invoices"],
  ["payments"],
  ["patient-billing"],
  // Patient history carries billed/paid/outstanding totals.
  ["patients"],
  ["income"],
  ["expenses"],
  ["payroll"],
  ["pharmacy"],
  ["daily-records"],
  ["dashboard"],
  ["shifts"],
  ["global-search"],
  // Audit entries are stored under the settings root.
  ["settings"],
] as const;

export function invalidateFinancialViews(queryClient: QueryClient) {
  return Promise.all(
    FINANCIAL_VIEW_QUERY_KEYS.map((queryKey) =>
      queryClient.invalidateQueries({ queryKey }),
    ),
  );
}
