import { useState } from "react";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useRejectPrintRequest } from "../hooks/usePrintRequests";
import { rejectPrintRequestSchema, type PrintRequest } from "../schemas/printRequestSchema";

type Props = {
  request: PrintRequest | null;
  onOpenChange: (open: boolean) => void;
};

export function RejectPrintDialog({ request, onOpenChange }: Props) {
  const [reason, setReason] = useState("");
  const [error, setError] = useState<string | null>(null);
  const reject = useRejectPrintRequest();

  const close = (open: boolean) => {
    if (!open) {
      setReason("");
      setError(null);
    }
    onOpenChange(open);
  };

  const submit = (event: React.MouseEvent) => {
    event.preventDefault();
    if (!request) return;
    const parsed = rejectPrintRequestSchema.safeParse({ reason });
    if (!parsed.success) {
      setError(parsed.error.issues[0]?.message ?? "Invalid reason");
      return;
    }
    reject.mutate({ id: request.id, input: parsed.data }, { onSuccess: () => close(false) });
  };

  return (
    <AlertDialog open={request !== null} onOpenChange={close}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Reject print for {request?.patientName}?</AlertDialogTitle>
          <AlertDialogDescription>Reception will see your reason and can ask again.</AlertDialogDescription>
        </AlertDialogHeader>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="reject-reason">Reason</Label>
          <Textarea
            id="reject-reason"
            value={reason}
            onChange={(event) => setReason(event.target.value)}
            placeholder="e.g. CBC not yet verified"
          />
          {error && <p className="mt-1.5 text-sm text-destructive">{error}</p>}
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            onClick={submit}
            disabled={reject.isPending || reason.trim().length < 5}
            className="bg-destructive text-white hover:bg-destructive/90"
          >
            {reject.isPending ? "Rejecting…" : "Reject"}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
