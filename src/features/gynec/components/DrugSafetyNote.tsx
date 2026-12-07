import { Ban, TriangleAlert } from "lucide-react";

import type { DrugSafety } from "../schemas/gynecSchema";

/**
 * Advisory line under a medicine row while the patient is pregnant. It never
 * blocks the prescription; the PDF prints the same caution.
 */
export function DrugSafetyNote({ safety }: { safety: DrugSafety | undefined }) {
  if (!safety || (safety.severity !== "contraindicated" && safety.severity !== "caution")) return null;
  const blocked = safety.severity === "contraindicated";
  return (
    <div role="note" className={blocked
      ? "flex gap-2 rounded-md border border-destructive/40 bg-destructive/10 p-2 text-sm text-destructive"
      : "flex gap-2 rounded-md border border-amber-500/40 bg-amber-500/10 p-2 text-sm text-amber-700 dark:text-amber-400"}>
      {blocked ? <Ban className="mt-0.5 size-4 shrink-0" aria-hidden /> : <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden />}
      <div>
        <p className="font-medium">
          {blocked ? `CONTRAINDICATED in pregnancy (category ${safety.category})` : `Use with caution in pregnancy (category ${safety.category})`}
        </p>
        {safety.note && <p className="text-xs">{safety.note}</p>}
      </div>
    </div>
  );
}
