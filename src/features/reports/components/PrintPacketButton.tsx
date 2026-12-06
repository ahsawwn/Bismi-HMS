import { useState } from "react";
import { Printer } from "lucide-react";

import { usePrintReadiness } from "@/features/consultations/hooks/useConsultations";
import { Button } from "@/shared/components/ui/button";
import { PrintRequestDialog } from "@/features/print-requests/components/PrintRequestDialog";
import { FormMessage } from "@/shared/components/ui/form";

export function PrintPacketButton({ visitId }: { visitId: number }) {
  const readiness = usePrintReadiness(visitId);
  const [open, setOpen] = useState(false);

  if (readiness.isError) {
    return (
      <FormMessage>
        Could not check print readiness: {readiness.error.message}
      </FormMessage>
    );
  }

  const blockers = readiness.data?.blockers ?? [];
  const ready = readiness.data?.ready ?? false;
  const detail = readiness.isPending
    ? "Checking…"
    : ready
      ? "Ready to print"
      : blockers.join("; ");

  return (
    <div className="flex flex-wrap items-center gap-2">
      <Button
        size="sm"
        variant="outline"
        disabled={!ready}
        title={ready ? "Ask the lab to approve, then print" : detail}
        onClick={() => setOpen(true)}
      >
        <Printer /> Print packet
      </Button>
      <span className="max-w-xs truncate text-xs text-muted-foreground">{detail}</span>
      <PrintRequestDialog visitId={visitId} open={open} onOpenChange={setOpen} />
    </div>
  );
}
