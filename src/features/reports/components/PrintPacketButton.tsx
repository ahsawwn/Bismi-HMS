import { Printer } from "lucide-react";

import { usePrintReadiness } from "@/features/consultations/hooks/useConsultations";
import { Button } from "@/shared/components/ui/button";
import { usePrintVisitPacket } from "../hooks/useReports";

export function PrintPacketButton({ visitId }: { visitId: number }) {
  const readiness = usePrintReadiness(visitId);
  const print = usePrintVisitPacket();

  if (readiness.isError) {
    return (
      <p className="mt-1.5 text-sm text-destructive">
        Could not check print readiness: {readiness.error.message}
      </p>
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
        disabled={!ready || print.isPending}
        title={ready ? "Open the combined print packet" : detail}
        onClick={() => print.mutate(visitId)}
      >
        <Printer /> {print.isPending ? "Opening…" : "Print packet"}
      </Button>
      <span className="max-w-xs truncate text-xs text-muted-foreground">{detail}</span>
    </div>
  );
}
