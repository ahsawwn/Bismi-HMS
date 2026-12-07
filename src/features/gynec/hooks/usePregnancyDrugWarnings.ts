import { useDebounced } from "@/features/payments/hooks/useDebounced";
import type { DrugSafety } from "../schemas/gynecSchema";
import { useDrugChecks, useGynecContext } from "./useGynec";

/**
 * Pregnancy advice per medicine name for a gynec consult with an active
 * pregnancy; otherwise every lookup is undefined. Advisory only.
 */
export function usePregnancyDrugWarnings(visitId: number | undefined, names: string[]) {
  const context = useGynecContext(visitId ?? 0, Boolean(visitId));
  const pregnancy = context.data?.enabled ? context.data.activePregnancy : null;
  // Typing a name should not send a check per keystroke.
  const settled = useDebounced(names.join("\n"), 400).split("\n");
  const checks = useDrugChecks(settled, pregnancy?.gestation?.weeks ?? null, Boolean(pregnancy));
  const byName = new Map<string, DrugSafety>((checks.data ?? []).map((row) => [row.drugName.toLowerCase(), row]));
  return {
    pregnant: Boolean(pregnancy),
    lookup: (name: string | null | undefined) => (pregnancy && name ? byName.get(name.trim().toLowerCase()) : undefined),
  };
}
