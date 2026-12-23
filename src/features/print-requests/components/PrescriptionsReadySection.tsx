import { Pill, Printer } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { useOpenPrintRequest, useReadyPrescriptions, useRequestPrint } from "../hooks/usePrintRequests";
import { visitLine, type ReadyPrescription } from "../schemas/printRequestSchema";
import { Highlight } from "./Highlight";

type Props = { highlightVisitId: number | null };

/**
 * Finished consults whose labs (if any) are done. Printing one releases it as a
 * normal prescription request (no approval needed) and opens it at once.
 */
export function PrescriptionsReadySection({ highlightVisitId }: Props) {
  const ready = useReadyPrescriptions();
  const ask = useRequestPrint();
  const open = useOpenPrintRequest();
  const busy = ask.isPending || open.isPending;

  const print = (visitId: number) =>
    ask.mutate({ visitId, labOrderId: null, kind: "prescription" }, { onSuccess: (request) => open.mutate(request) });

  if (ready.isError) {
    return <p className="text-sm text-destructive">Could not load prescriptions: {ready.error.message}</p>;
  }
  const rows = ready.data ?? [];
  if (rows.length === 0) return null;
  return (
    <section className="flex flex-col gap-3" aria-labelledby="prescriptions-ready-heading">
      <h2 id="prescriptions-ready-heading" className="text-lg font-semibold">
        Prescriptions ready
      </h2>
      {rows.map((row) => (
        <Highlight key={row.visitId} on={row.visitId === highlightVisitId}>
          <PrescriptionRow row={row} busy={busy} onPrint={() => print(row.visitId)} />
        </Highlight>
      ))}
    </section>
  );
}

function PrescriptionRow({ row, busy, onPrint }: { row: ReadyPrescription; busy: boolean; onPrint: () => void }) {
  return (
    <Card className="p-5">
      <CardContent className="flex flex-wrap items-center gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-baseline gap-x-2">
            <p className="truncate font-medium">{row.patientName}</p>
            <PatientCnic cnic={row.patientCnic} />
          </div>
          <p className="text-xs text-muted-foreground">{visitLine(row)} · consult finished</p>
        </div>
        <Pill className="size-4 text-muted-foreground" aria-hidden />
        <Button size="sm" onClick={onPrint} disabled={busy}>
          <Printer /> Print Prescription
        </Button>
      </CardContent>
    </Card>
  );
}
