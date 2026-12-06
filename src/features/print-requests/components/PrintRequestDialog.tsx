import { useEffect, useRef, useState } from "react";
import { Printer } from "lucide-react";

import { usePrintVisitPacket } from "@/features/reports/hooks/useReports";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { RequestState } from "./RequestState";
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
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Print packet</DialogTitle>
          <DialogDescription>
            The lab must approve the report before it can be printed.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <RequestState document="packet" status={current?.status} reason={current?.reason ?? null} error={poll.error?.message} />
        </DialogBody>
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
