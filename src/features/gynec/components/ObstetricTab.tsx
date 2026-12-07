import { useState } from "react";
import { Baby } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useGynecAccess } from "../hooks/useGynecAccess";
import { useObstetricRecord } from "../hooks/useGynec";
import type { PregnancyDetail, UltrasoundReport } from "../schemas/gynecSchema";
import { DeliveryDialog } from "./DeliveryDialog";
import { PregnancyCard } from "./PregnancyCard";
import { PregnancyDialog } from "./PregnancyDialog";
import { UltrasoundDialog } from "./UltrasoundDialog";

type Open =
  | { kind: "new" }
  | { kind: "edit" | "deliver"; detail: PregnancyDetail }
  | { kind: "us"; detail: PregnancyDetail | null; report?: UltrasoundReport }
  | null;

/** Patient → Obstetric: current pregnancy, past pregnancies with outcomes, other scans. */
export function ObstetricTab({ patientId, bloodGroup }: { patientId: number; bloodGroup: string | null }) {
  const record = useObstetricRecord(patientId);
  const { canWrite } = useGynecAccess();
  const [open, setOpen] = useState<Open>(null);
  if (record.isPending) return <Skeleton className="h-48 w-full" />;
  if (record.isError) return <p className="text-sm text-destructive">{record.error.message}</p>;
  const { pregnancies, otherUltrasounds } = record.data;
  const hasActive = pregnancies.some((d) => d.pregnancy.status === "active");

  return (
    <div className="space-y-4">
      {canWrite && !hasActive && (
        <div className="flex justify-end"><Button onClick={() => setOpen({ kind: "new" })}><Baby /> New pregnancy record</Button></div>
      )}
      {pregnancies.length === 0 && (
        <EmptyState icon={Baby} title="No pregnancy records" description="Records start from a gynecology consult or here." />
      )}
      {pregnancies.map((detail) => (
        <PregnancyCard key={detail.pregnancy.id} detail={detail} canWrite={canWrite}
          onEdit={() => setOpen({ kind: "edit", detail })}
          onDeliver={() => setOpen({ kind: "deliver", detail })}
          onUltrasound={(report) => setOpen({ kind: "us", detail, report })} />
      ))}
      {otherUltrasounds.length > 0 && (
        <section className="rounded-md border p-3">
          <h3 className="mb-1 text-sm font-medium">Other scans</h3>
          <ul className="space-y-1 text-sm">
            {otherUltrasounds.map((r) => (
              <li key={r.id} className="flex justify-between gap-2">
                <span>{(r.scanDate ?? r.createdAt).slice(0, 10)} · {r.scanType.replace("_", " ")} · {r.signedAt ? "signed" : "draft"}</span>
                <Button size="sm" variant="link" onClick={() => setOpen({ kind: "us", detail: null, report: r })}>Open</Button>
              </li>
            ))}
          </ul>
        </section>
      )}
      {open?.kind === "new" && <PregnancyDialog patientId={patientId} bloodGroup={bloodGroup} onClose={() => setOpen(null)} />}
      {open?.kind === "edit" && <PregnancyDialog patientId={patientId} pregnancy={open.detail.pregnancy} onClose={() => setOpen(null)} />}
      {open?.kind === "deliver" && <DeliveryDialog detail={open.detail} onClose={() => setOpen(null)} />}
      {open?.kind === "us" && (
        <UltrasoundDialog patientId={patientId} visitId={null} report={open.report} onClose={() => setOpen(null)}
          pregnancy={open.detail?.pregnancy.status === "active" ? open.detail.pregnancy : null} />
      )}
    </div>
  );
}
