import { useEffect, useRef, useState } from "react";
import { CircleCheck, Loader2, Printer, XCircle } from "lucide-react";

import { usePrintVisitPacket } from "@/features/reports/hooks/useReports";
import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { useMarkPrinted, usePollPrintRequest, useRequestPrint } from "../hooks/usePrintRequests";

type Props = {
  visitId: number;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

/** Reception asks the lab to approve a print, waits (3s polling), then prints once approved. */
export function PrintRequestDialog({ visitId, open, onOpenChange }: Props) {
  const [requestId, setRequestId] = useState<number | null>(null);
  const handled = useRef<number | null>(null);
  const request = useRequestPrint();
  const poll = usePollPrintRequest(requestId);
  const print = usePrintVisitPacket();
  const markPrinted = useMarkPrinted();
  const current = poll.data ?? request.data;

  const ask = () => {
    handled.current = null;
    request.mutate({ visitId, kind: "packet" }, { onSuccess: (data) => setRequestId(data.id) });
  };

  // Side effect on a status change (not data fetching): print once, then record it.
  useEffect(() => {
    if (current?.status !== "approved" || handled.current === current.id) return;
    handled.current = current.id;
    const id = current.id;
    print.mutate(visitId, { onSuccess: () => markPrinted.mutate(id) });
  }, [current, visitId, print, markPrinted]);

  const close = (next: boolean) => {
    if (!next) {
      setRequestId(null);
      request.reset();
    }
    onOpenChange(next);
  };

  return (
    <Dialog open={open} onOpenChange={close}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Print packet</DialogTitle>
          <DialogDescription>
            The lab must approve the report before it can be printed.
          </DialogDescription>
        </DialogHeader>

        <RequestState status={current?.status} reason={current?.reason ?? null} error={poll.error?.message} />

        <DialogFooter>
          {current?.status === "rejected" ? (
            <Button onClick={ask} disabled={request.isPending}>
              <Printer /> Request again
            </Button>
          ) : !current ? (
            <Button onClick={ask} disabled={request.isPending}>
              <Printer /> {request.isPending ? "Sending…" : "Send to lab"}
            </Button>
          ) : (
            <Button variant="outline" onClick={() => close(false)}>
              Close
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function RequestState({
  status,
  reason,
  error,
}: {
  status?: string;
  reason: string | null;
  error?: string;
}) {
  if (error) return <p className="text-sm text-destructive">Could not check the request: {error}</p>;
  if (!status) return <p className="text-sm text-muted-foreground">No request sent yet.</p>;
  if (status === "pending") {
    return (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <Loader2 className="size-4 animate-spin" /> Waiting for the lab to approve…
      </p>
    );
  }
  if (status === "rejected") {
    return (
      <Alert variant="destructive">
        <XCircle />
        <AlertTitle>The lab rejected this print</AlertTitle>
        <AlertDescription>{reason ?? "No reason given."}</AlertDescription>
      </Alert>
    );
  }
  return (
    <p className="flex items-center gap-2 text-sm">
      <CircleCheck className="size-4 text-primary" />
      {status === "printed" ? "Printed." : "Approved — opening the packet…"}
    </p>
  );
}
