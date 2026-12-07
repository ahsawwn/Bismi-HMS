import { Baby, FileImage, SquarePen } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { DELIVERY_TYPES, OUTCOMES, SCAN_LABELS } from "../lib/labels";
import type { PregnancyDetail, UltrasoundReport } from "../schemas/gynecSchema";
import { PregnancySummary } from "./PregnancySummary";

const bp = (s: number | null, d: number | null) => (s && d ? `${s}/${d}` : "—");
const v = (value: number | string | null, unit = "") => (value === null || value === "" ? "—" : `${value}${unit}`);

/** One pregnancy: summary, ANC visits (oldest first), ultrasounds, deliveries. */
export function PregnancyCard({ detail, canWrite, onEdit, onDeliver, onUltrasound }: {
  detail: PregnancyDetail; canWrite: boolean;
  onEdit: () => void; onDeliver: () => void; onUltrasound: (report?: UltrasoundReport) => void;
}) {
  const { pregnancy, ancVisits, ultrasounds, deliveries } = detail;
  const active = pregnancy.status === "active";
  return (
    <Card>
      <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-2">
        <CardTitle className="text-base">{active ? "Current pregnancy" : `Pregnancy · LMP ${formatDisplayDate(pregnancy.lmpDate)}`}</CardTitle>
        {active && canWrite && (
          <div className="flex flex-wrap gap-2">
            <Button size="sm" variant="outline" onClick={() => onUltrasound()}><FileImage /> Ultrasound</Button>
            <Button size="sm" variant="outline" onClick={onEdit}><SquarePen /> Edit</Button>
            <Button size="sm" onClick={onDeliver}><Baby /> Record delivery</Button>
          </div>
        )}
      </CardHeader>
      <CardContent className="space-y-4">
        <PregnancySummary pregnancy={pregnancy} />
        {pregnancy.statusNote && <p className="text-sm text-muted-foreground">{pregnancy.statusNote}</p>}
        <section>
          <h3 className="mb-1 text-sm font-medium">ANC visits ({ancVisits.length})</h3>
          {ancVisits.length === 0 ? <p className="text-sm text-muted-foreground">None recorded.</p> : (
            <div className="overflow-x-auto">
              <table className="w-full text-sm">
                <thead className="text-left text-xs text-muted-foreground">
                  <tr><th className="py-1 pr-3">Date</th><th className="pr-3">GA</th><th className="pr-3">Wt</th><th className="pr-3">BP</th><th className="pr-3">FH</th><th className="pr-3">FHR</th><th className="pr-3">Hb</th><th className="pr-3">Pres.</th><th>Doctor</th></tr>
                </thead>
                <tbody className="tabular">
                  {ancVisits.map((a) => (
                    <tr key={a.id} className="border-t">
                      <td className="py-1 pr-3">{formatDisplayDate(a.createdAt.slice(0, 10))}</td>
                      <td className="pr-3">{a.gestationWeeks !== null ? `${a.gestationWeeks}w ${a.gestationDays ?? 0}d` : "—"}</td>
                      <td className="pr-3">{v(a.weightKg, " kg")}</td>
                      <td className="pr-3">{bp(a.bpSystolic, a.bpDiastolic)}</td>
                      <td className="pr-3">{v(a.fundalHeightCm, " cm")}</td>
                      <td className="pr-3">{v(a.fetalHeartRate)}</td>
                      <td className="pr-3">{v(a.hemoglobin)}</td>
                      <td className="pr-3">{v(a.presentation)}</td>
                      <td>{a.doctorName ?? "—"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
        <section>
          <h3 className="mb-1 text-sm font-medium">Ultrasounds ({ultrasounds.length})</h3>
          {ultrasounds.length === 0 ? <p className="text-sm text-muted-foreground">None.</p> : (
            <ul className="space-y-1 text-sm">
              {ultrasounds.map((r) => (
                <li key={r.id} className="flex flex-wrap items-center justify-between gap-2">
                  <span>{formatDisplayDate((r.scanDate ?? r.createdAt).slice(0, 10))} · {SCAN_LABELS[r.scanType]}
                    {r.gestationalAgeWeeks !== null && ` · ${r.gestationalAgeWeeks}w ${r.gestationalAgeDays ?? 0}d`}
                    {" · "}{r.signedAt ? "signed" : "draft"}</span>
                  <Button size="sm" variant="link" onClick={() => onUltrasound(r)}>Open</Button>
                </li>
              ))}
            </ul>
          )}
        </section>
        {deliveries.map((d) => (
          <section key={d.id} className="rounded-md bg-muted/40 p-3 text-sm">
            <p className="font-medium">{DELIVERY_TYPES[d.deliveryType] ?? d.deliveryType} · {OUTCOMES[d.outcome] ?? d.outcome}</p>
            <p className="text-muted-foreground tabular">
              {formatDisplayDate((d.deliveryDate ?? d.createdAt).slice(0, 10))} · {v(d.babyWeightGrams, " g")} · Apgar {v(d.apgar1min)}/{v(d.apgar5min)}
              {d.sex && ` · ${d.sex}`}{d.surgeryProcedure && ` · OT: ${d.surgeryProcedure}`}
            </p>
          </section>
        ))}
      </CardContent>
    </Card>
  );
}
