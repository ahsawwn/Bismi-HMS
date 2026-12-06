import { useEffect, useRef } from "react";
import { Printer } from "lucide-react";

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
import { useOpenPrintRequest, usePollPrintRequest } from "../hooks/usePrintRequests";
import { visitLine, type PrintRequest } from "../schemas/printRequestSchema";
import { RequestState } from "./RequestState";

type Props = {
  /** The request already sent to the lab; null keeps the dialog closed. */
  request: PrintRequest | null;
  asking: boolean;
  onAskAgain: () => void;
  onClose: () => void;
};

/** Waits for the lab's decision, then opens the report by itself. */
export function LabReportPrintDialog({ request, asking, onAskAgain, onClose }: Props) {
  const poll = usePollPrintRequest(request?.id ?? null);
  const print = useOpenPrintRequest();
  const opened = useRef<number | null>(null);
  const current = poll.data ?? request;

  // Side effect on a status change (not data fetching): open the report once.
  useEffect(() => {
    if (current?.status !== "approved" || opened.current === current.id) return;
    opened.current = current.id;
    print.mutate(current);
  }, [current, print]);

  const released = current?.status === "approved" || current?.status === "printed";
  return (
    <Dialog open={request !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>
            {current?.status === "pending" ? "Waiting for lab approval" : "Print lab report"}
          </DialogTitle>
          <DialogDescription>
            {current && `${current.patientName} · ${visitLine(current)}`}
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <RequestState
            document="report"
            status={current?.status}
            reason={current?.reason ?? null}
            error={poll.error?.message}
          />
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            Close
          </Button>
          {current?.status === "rejected" && (
            <Button onClick={onAskAgain} disabled={asking}>
              <Printer /> Request again
            </Button>
          )}
          {released && current && (
            <Button onClick={() => print.mutate(current)} disabled={print.isPending}>
              <Printer /> Open report
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
