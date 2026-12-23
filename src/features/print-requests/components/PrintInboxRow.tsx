import { Link } from "react-router-dom";
import { ArrowUpRight, CheckCircle2, Download, Printer } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { Card, CardContent } from "@/shared/components/ui/card";
import { PRINT_KIND_LABELS, visitLine, type PrintRequest } from "../schemas/printRequestSchema";
import { VisitChargesSummary } from "./VisitChargesSummary";

interface PrintInboxRowProps {
  request: PrintRequest;
  onOpen: () => void;
  onSave: () => void;
  onDirectPrint: () => void;
  canDirectPrint: boolean;
  busy: boolean;
}

export function PrintInboxRow({
  request,
  onOpen,
  onSave,
  onDirectPrint,
  canDirectPrint,
  busy,
}: PrintInboxRowProps) {
  const clinicalPdf = request.kind === "lab_report" || request.kind === "prescription";
  const billingHandoff = request.kind === "billing_handoff";
  // Clinical sheets carry no money, so only bills list their charges.
  const billed = billingHandoff || request.kind === "invoice" || request.kind === "packet";

  return (
    <Card className="p-5">
      <CardContent className="flex flex-wrap items-center gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-baseline gap-x-2">
            <p className="truncate font-medium">{request.patientName}</p>
            <PatientCnic cnic={request.patientCnic} />
          </div>
          <p className="text-xs text-muted-foreground">
            {visitLine(request)} · from {request.requestedBy} · {request.createdAt}
          </p>
        </div>
        <Badge variant="secondary">{PRINT_KIND_LABELS[request.kind]}</Badge>
        {request.printedAt ? (
          <Badge variant="outline" className="gap-1">
            <CheckCircle2 className="size-3" /> Printed
          </Badge>
        ) : null}
        {billingHandoff ? (
          <Button asChild size="sm">
            <Link to={`/visits/${request.visitId}`}>
              Open for billing <ArrowUpRight />
            </Link>
          </Button>
        ) : (
          <>
            {clinicalPdf && (
              <>
                <Button size="sm" variant="outline" onClick={onSave} disabled={busy}>
                  <Download /> Save PDF
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={onDirectPrint}
                  disabled={busy || !canDirectPrint}
                  title={canDirectPrint ? "Send to the desktop printer" : "Direct printing is desktop-only"}
                >
                  <Printer /> Print A4
                </Button>
              </>
            )}
            <Button size="sm" onClick={onOpen} disabled={busy}>
              <Printer /> {request.printedAt ? "Reprint" : "Print"}
            </Button>
          </>
        )}
        {billed && <VisitChargesSummary visitId={request.visitId} />}
      </CardContent>
    </Card>
  );
}
