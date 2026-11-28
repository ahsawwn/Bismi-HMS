import { CheckCircle2, Printer, RotateCw } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useOpenPrintRequest, usePrintInbox } from "./hooks/usePrintRequests";
import { PRINT_KIND_LABELS, type PrintRequest } from "./schemas/printRequestSchema";

/** Everything clinical staff released for reception, including reprints. */
export default function PrintInboxPage() {
  const inbox = usePrintInbox();
  const open = useOpenPrintRequest();

  return (
    <div className="flex flex-col gap-6">
      <PageHeader
        title="Print inbox"
        description="Prescriptions and approved lab reports sent here by doctors and the lab."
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
            <PrintInboxRow key={request.id} request={request} onPrint={() => open.mutate(request)} busy={open.isPending} />
          ))}
        </div>
      )}
    </div>
  );
}

function PrintInboxRow({
  request,
  onPrint,
  busy,
}: {
  request: PrintRequest;
  onPrint: () => void;
  busy: boolean;
}) {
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
        <Button size="sm" onClick={onPrint} disabled={busy}>
          <Printer /> {request.printedAt ? "Reprint" : "Print"}
        </Button>
      </CardContent>
    </Card>
  );
}
