import { AlertTriangle } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { gestationLabel, STATUS_LABELS } from "../lib/labels";
import type { Pregnancy } from "../schemas/gynecSchema";

/** "G2 P1 A0 L1 — 14w 2d — EDD 08 Jun 2026", with blood group and high-risk reasons. */
export function PregnancySummary({ pregnancy: p }: { pregnancy: Pregnancy }) {
  const edd = p.eddByScan ?? p.eddDate;
  return (
    <div className="space-y-1.5">
      <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm font-medium tabular">
        <span>{p.obstetricCode}</span>
        {p.status === "active" ? (
          <>
            <span aria-hidden>—</span><span>{gestationLabel(p.gestation)}</span>
            <span aria-hidden>—</span><span>EDD {formatDisplayDate(edd)}{p.eddByScan ? " (scan)" : ""}</span>
          </>
        ) : (
          <Badge variant="secondary">{STATUS_LABELS[p.status]}</Badge>
        )}
        {p.bloodGroup && <Badge variant="outline">{p.bloodGroup}</Badge>}
        {p.highRisk && (
          <Badge variant="destructive" className="gap-1"><AlertTriangle className="size-3" aria-hidden /> High risk</Badge>
        )}
      </p>
      {p.highRisk && p.highRiskReasons.length > 0 && (
        <p className="text-xs text-destructive">{p.highRiskReasons.join(" · ")}</p>
      )}
      <p className="text-xs text-muted-foreground">LMP {formatDisplayDate(p.lmpDate)}</p>
    </div>
  );
}
