import { useState } from "react";
import { Baby, ChevronDown, FileImage, Scissors, SquarePen } from "lucide-react";

import { ScheduleSurgeryDialog } from "@/features/ot/components/ScheduleSurgeryDialog";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useGynecContext } from "../hooks/useGynec";
import { SCAN_LABELS } from "../lib/labels";
import type { UltrasoundReport } from "../schemas/gynecSchema";
import { AncPanel } from "./AncPanel";
import { PregnancyDialog } from "./PregnancyDialog";
import { PregnancySummary } from "./PregnancySummary";
import { UltrasoundDialog } from "./UltrasoundDialog";

type Open = { kind: "pregnancy" | "edit" | "ot" } | { kind: "us"; report?: UltrasoundReport } | null;

/**
 * "Obstetric / Gynec" block of the consult. Rendered only when the server says
 * the workflow is on for this doctor (specialty gate); a consult never needs a
 * pregnancy record.
 */
export function ObstetricSection({ visitId, disabled, onSuggestComplaint }: {
  visitId: number; disabled: boolean; onSuggestComplaint: (text: string) => void;
}) {
  const context = useGynecContext(visitId);
  const [expanded, setExpanded] = useState(true);
  const [open, setOpen] = useState<Open>(null);
  if (context.isPending) return <Skeleton className="h-12 w-full" />;
  if (context.isError || !context.data.enabled || context.data.patientGender === "male") return null;
  const { activePregnancy: pregnancy, anc, ultrasounds, patientId, suggestedComplaint } = context.data;
  if (!patientId) return null;

  return (
    <section className="rounded-md border" aria-label="Obstetric / Gynec">
      <button type="button" className="flex w-full items-center justify-between gap-2 p-3 text-left text-sm font-medium"
        aria-expanded={expanded} onClick={() => setExpanded((value) => !value)}>
        <span className="inline-flex items-center gap-2"><Baby className="size-4" aria-hidden /> Obstetric / Gynec</span>
        <ChevronDown className={cn("size-4 transition-transform", expanded && "rotate-180")} aria-hidden />
      </button>
      {expanded && (
        <div className="space-y-4 border-t p-3">
          {pregnancy ? (
            <>
              <PregnancySummary pregnancy={pregnancy} />
              <div className="flex flex-wrap gap-2">
                {suggestedComplaint && (
                  <Button type="button" size="sm" variant="secondary" disabled={disabled} onClick={() => onSuggestComplaint(suggestedComplaint)}>
                    Use “{suggestedComplaint}”
                  </Button>
                )}
                <Button type="button" size="sm" variant="outline" disabled={disabled} onClick={() => setOpen({ kind: "us" })}>
                  <FileImage /> Order ultrasound
                </Button>
                <Button type="button" size="sm" variant="outline" disabled={disabled} onClick={() => setOpen({ kind: "ot" })}>
                  <Scissors /> Refer to OT
                </Button>
                <Button type="button" size="sm" variant="ghost" disabled={disabled} onClick={() => setOpen({ kind: "edit" })}>
                  <SquarePen /> Edit pregnancy
                </Button>
              </div>
              <AncPanel key={pregnancy.id} pregnancyId={pregnancy.id} visitId={visitId} anc={anc} disabled={disabled} />
            </>
          ) : (
            <div className="flex flex-wrap items-center gap-2">
              <p className="mr-auto text-sm text-muted-foreground">No active pregnancy record. Not every gynec consult needs one.</p>
              <Button type="button" size="sm" disabled={disabled} onClick={() => setOpen({ kind: "pregnancy" })}>Start new pregnancy record</Button>
              <Button type="button" size="sm" variant="outline" disabled={disabled} onClick={() => setOpen({ kind: "us" })}>
                <FileImage /> Pelvic ultrasound
              </Button>
            </div>
          )}
          {ultrasounds.length > 0 && (
            <ul className="space-y-1 text-sm">
              {ultrasounds.map((report) => (
                <li key={report.id} className="flex items-center justify-between gap-2">
                  <span>{SCAN_LABELS[report.scanType]} · {report.signedAt ? "signed" : "draft"}</span>
                  <Button type="button" size="sm" variant="link" onClick={() => setOpen({ kind: "us", report })}>Open</Button>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      {open?.kind === "pregnancy" && <PregnancyDialog patientId={patientId} onClose={() => setOpen(null)} />}
      {open?.kind === "edit" && pregnancy && <PregnancyDialog patientId={patientId} pregnancy={pregnancy} onClose={() => setOpen(null)} />}
      {open?.kind === "us" && (
        <UltrasoundDialog patientId={patientId} visitId={visitId} pregnancy={pregnancy} report={open.report} onClose={() => setOpen(null)} />
      )}
      {open?.kind === "ot" && (
        <ScheduleSurgeryDialog visitId={visitId} initialProcedure="Lower segment caesarean section (LSCS)" stayOnPage onClose={() => setOpen(null)} />
      )}
    </section>
  );
}
