import { useEffect, useRef, useState } from "react";
import { Check, Printer, X } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { RejectPrintDialog } from "./components/RejectPrintDialog";
import { useApprovePrintRequest, usePendingPrintRequests } from "./hooks/usePrintRequests";
import { PRINT_KIND_LABELS, visitLine, type PrintRequest } from "./schemas/printRequestSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

function useNewRequestToasts(requests: PrintRequest[] | undefined) {
  const seen = useRef<Set<number> | null>(null);
  useEffect(() => {
    if (!requests) return;
    const ids = new Set(requests.map((r) => r.id));
    if (seen.current) {
      const fresh = requests.filter((r) => !seen.current?.has(r.id));
      if (fresh.length === 1) toast.info(`New print request: ${fresh[0].patientName}`);
      else if (fresh.length > 1) toast.info(`${fresh.length} new print requests`);
    }
    seen.current = ids;
  }, [requests]);
}

export default function PrintApprovalsPage() {
  const pending = usePendingPrintRequests(5_000);
  const approve = useApprovePrintRequest();
  const [rejecting, setRejecting] = useState<PrintRequest | null>(null);
  useNewRequestToasts(pending.data);

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Print approvals"
        description="Reception is waiting on these. The list refreshes every 5 seconds."
      />
      {pending.isPending ? (
        <div className="flex flex-col gap-3">
          <Skeleton className="h-16" />
          <Skeleton className="h-16" />
        </div>
      ) : pending.isError ? (
        <p className="text-sm text-destructive">Could not load requests: {pending.error.message}</p>
      ) : pending.data.length === 0 ? (
        <EmptyState icon={Printer} title="Nothing waiting" description="New print requests appear here automatically." />
      ) : (
        <div className="flex flex-col gap-3">
          {pending.data.map((request) => (
            <Card key={request.id}>
              <CardContent className="flex flex-wrap items-center gap-3">
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium">{request.patientName}</p>
                  <p className="text-xs text-muted-foreground">
                    {visitLine(request)} · asked by {request.requestedBy} · {request.createdAt}
                  </p>
                </div>
                <Badge variant="secondary">{PRINT_KIND_LABELS[request.kind]}</Badge>
                <Button size="sm" disabled={approve.isPending} onClick={() => approve.mutate(request.id)}>
                  <Check /> Approve
                </Button>
                <Button size="sm" variant="outline" onClick={() => setRejecting(request)}>
                  <X /> Reject
                </Button>
              </CardContent>
            </Card>
          ))}
        </div>
      )}
      <RejectPrintDialog request={rejecting} onOpenChange={(open) => !open && setRejecting(null)} />
    </PageContainer>
  );
}
