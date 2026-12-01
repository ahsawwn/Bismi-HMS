import { CircleCheck, Loader2, XCircle } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";

/** What a print request is waiting for, in words. */
export function RequestState({
  document,
  status,
  reason,
  error,
}: {
  document: string;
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
      {status === "printed" ? "Approved and opened for printing." : `Approved — opening the ${document}…`}
    </p>
  );
}
