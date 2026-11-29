import { Link } from "react-router-dom";
import { ArrowUpRight, CheckCircle2, Download, Printer, RotateCw } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import {
  useDesktopPrintAvailable,
  useDirectPrintRequest,
  useOpenPrintRequest,
  usePrintInbox,
  useSavePrintRequest,
} from "./hooks/usePrintRequests";
import { PRINT_KIND_LABELS, type PrintRequest } from "./schemas/printRequestSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

/** Everything clinical staff released for reception, including reprints. */
export default function PrintInboxPage() {
  const inbox = usePrintInbox();
  const open = useOpenPrintRequest();
  const save = useSavePrintRequest();
  const direct = useDirectPrintRequest();
  const desktopPrint = useDesktopPrintAvailable();
  const busy = open.isPending || save.isPending || direct.isPending;

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Print inbox"
        description="Prescriptions, approved lab reports, and lab billing handoffs sent here by clinical staff."
        action={
          <Button size="sm" variant="outline" onClick={() => inbox.refetch()} disabled={inbox.isFetching}>
            <RotateCw /> Refresh
          </Button>
        }
      />

      {inbox.isPending ? (
        <div className="flex flex-col gap-3">
          <Skeleton className="h-16" />
          <Skeleton className="h-16" />
          <Skeleton className="h-16" />
        </div>
      ) : inbox.isError ? (
        <p className="text-sm text-destructive">Could not load the print inbox: {inbox.error.message}</p>
      ) : inbox.data.length === 0 ? (
        <EmptyState
          icon={Printer}
          title="Nothing to print"
          description="Doctors and lab staff can send documents here. They appear automatically."
        />
      ) : (
        <div className="flex flex-col gap-3">
          {inbox.data.map((request) => (
            <PrintInboxRow
              key={request.id}
              request={request}
              onOpen={() => open.mutate(request)}
              onSave={() => save.mutate(request)}
              onDirectPrint={() => direct.mutate(request.id)}
              canDirectPrint={desktopPrint.data === true}
              busy={busy}
            />
          ))}
        </div>
      )}
    </PageContainer>
  );
}

interface PrintInboxRowProps {
  request: PrintRequest;
  onOpen: () => void;
  onSave: () => void;
  onDirectPrint: () => void;
  canDirectPrint: boolean;
  busy: boolean;
}

function PrintInboxRow({
  request,
  onOpen,
  onSave,
  onDirectPrint,
  canDirectPrint,
  busy,
}: PrintInboxRowProps) {
  const clinicalPdf = request.kind === "lab_report" || request.kind === "prescription";
  const billingHandoff = request.kind === "billing_handoff";

  return (
    <Card>
      <CardContent className="flex flex-wrap items-center gap-3">
        <div className="min-w-0 flex-1">
          <p className="truncate font-medium">{request.patientName}</p>
          <p className="text-xs text-muted-foreground">
            Visit #{request.visitId} · from {request.requestedBy} · {request.createdAt}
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
      </CardContent>
    </Card>
  );
}
