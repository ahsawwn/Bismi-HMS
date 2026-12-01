import { useState } from "react";
import { FlaskConical, Printer } from "lucide-react";

import { useLabOrders } from "@/features/labs/hooks/useLabs";
import type { LabOrderSummary } from "@/features/labs/schemas/labSchema";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { Card, CardContent } from "@/shared/components/ui/card";
import { useRequestPrint } from "../hooks/usePrintRequests";
import { reportsToRequest } from "../lib/readyReports";
import { visitLine, type PrintRequest } from "../schemas/printRequestSchema";
import { Highlight } from "./Highlight";
import { LabReportPrintDialog } from "./LabReportPrintDialog";

type Props = { inbox: PrintRequest[]; highlightVisitId: number | null };

/** Reports the lab has finished; printing one asks the lab to approve it first. */
export function LabReportsSection({ inbox, highlightVisitId }: Props) {
  const orders = useLabOrders();
  const ask = useRequestPrint();
  const [active, setActive] = useState<PrintRequest | null>(null);

  const request = (visitId: number, labOrderId: number | null) =>
    ask.mutate({ visitId, labOrderId, kind: "lab_report" }, { onSuccess: setActive });

  const ready = reportsToRequest(orders.data ?? [], inbox, highlightVisitId);
  return (
    <>
      {orders.isError && (
        <p className="text-sm text-destructive">Could not load lab reports: {orders.error.message}</p>
      )}
      {ready.length > 0 && (
        <section className="flex flex-col gap-3" aria-labelledby="lab-reports-heading">
          <h2 id="lab-reports-heading" className="text-sm font-semibold">
            Lab reports ready
          </h2>
          {ready.map((order) => (
            <Highlight key={order.id} on={order.visitId === highlightVisitId}>
              <ReportRow order={order} busy={ask.isPending} onPrint={() => request(order.visitId, order.id)} />
            </Highlight>
          ))}
        </section>
      )}
      <LabReportPrintDialog
        request={active}
        asking={ask.isPending}
        onAskAgain={() => active && request(active.visitId, active.labOrderId)}
        onClose={() => setActive(null)}
      />
    </>
  );
}

function ReportRow({ order, busy, onPrint }: { order: LabOrderSummary; busy: boolean; onPrint: () => void }) {
  return (
    <Card>
      <CardContent className="flex flex-wrap items-center gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-baseline gap-x-2">
            <p className="truncate font-medium">{order.patientName ?? "Unknown patient"}</p>
            <PatientCnic cnic={order.patientCnic} />
          </div>
          <p className="text-xs text-muted-foreground">
            {visitLine(order)} · completed {order.completedAt}
          </p>
        </div>
        <Badge variant="secondary" className="gap-1">
          <FlaskConical className="size-3" /> {order.testCount} {order.testCount === 1 ? "test" : "tests"}
        </Badge>
        <Button size="sm" onClick={onPrint} disabled={busy}>
          <Printer /> Print Lab Report
        </Button>
      </CardContent>
    </Card>
  );
}
