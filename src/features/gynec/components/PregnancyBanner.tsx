import { AlertTriangle, Baby } from "lucide-react";

import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { gestationLabel } from "../lib/labels";
import type { Pregnancy } from "../schemas/gynecSchema";

/** Strip under the patient header while a pregnancy is active; red when high risk. */
export function PregnancyBanner({ pregnancies, onOpen }: { pregnancies: Pregnancy[]; onOpen: () => void }) {
  const p = pregnancies.find((row) => row.status === "active");
  if (!p) return null;
  const tone = p.highRisk
    ? "border-destructive/40 bg-destructive/10 text-destructive"
    : "border-primary/30 bg-primary/5 text-foreground";
  return (
    <button type="button" onClick={onOpen}
      className={`flex w-full flex-wrap items-center gap-x-3 gap-y-1 rounded-lg border px-4 py-2 text-left text-sm ${tone}`}>
      {p.highRisk ? <AlertTriangle className="size-4 shrink-0" aria-hidden /> : <Baby className="size-4 shrink-0" aria-hidden />}
      <span className="font-medium">{p.highRisk ? "High-risk pregnancy" : "Pregnant"}</span>
      <span className="tabular">{p.obstetricCode} · {gestationLabel(p.gestation)} · EDD {formatDisplayDate(p.eddByScan ?? p.eddDate)}</span>
      {p.highRisk && p.highRiskReasons.length > 0 && <span>{p.highRiskReasons.join(" · ")}</span>}
    </button>
  );
}
