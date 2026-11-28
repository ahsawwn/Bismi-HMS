import { format } from "date-fns";
import { Check, ClipboardPlus, Pill, Printer } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import type { VisitToken } from "../schemas/queueSchema";
import { QueueStatusBadge } from "./QueueStatusBadge";

interface DoctorQueueCardsProps {
  tokens: VisitToken[];
  busyId: number | null;
  onMarkDone: (token: VisitToken) => void;
  onRecordConsultation: (token: VisitToken) => void;
  onPrescribe: (token: VisitToken) => void;
  onSendPrescription: (token: VisitToken) => void;
}

/** Thumb-first queue for a doctor with the patient standing in front of them. */
export function DoctorQueueCards({
  tokens,
  busyId,
  onMarkDone,
  onRecordConsultation,
  onPrescribe,
  onSendPrescription,
}: DoctorQueueCardsProps) {
  if (tokens.length === 0) {
    return (
      <p className="p-6 text-center text-sm text-muted-foreground">
        No tokens for this date.
      </p>
    );
  }

  return (
    <div className="space-y-3 p-3">
      {tokens.map((token) => {
        const actionable = token.status === "in_consult" || token.status === "done";
        return (
          <Card
            key={token.id}
            className={token.status === "in_consult" ? "border-primary/40 bg-primary/5" : undefined}
          >
            <CardContent className="space-y-3 p-4">
              <div className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 items-center gap-3">
                  <div className="flex size-12 shrink-0 items-center justify-center rounded-lg bg-primary text-base font-semibold text-primary-foreground tabular-nums">
                    {token.tokenLabel}
                  </div>
                  <div className="min-w-0">
                    <p className="truncate font-semibold">{token.patientName}</p>
                    <p className="text-xs text-muted-foreground">Visit #{token.visitId}</p>
                  </div>
                </div>
                <QueueStatusBadge status={token.status} />
              </div>

              <p className="text-xs text-muted-foreground">
                {token.calledAt
                  ? `Called ${format(new Date(token.calledAt), "h:mm a")}`
                  : "Waiting to be called"}
              </p>

              <div className="grid grid-cols-2 gap-2">
                <Button
                  size="sm"
                  variant="outline"
                  disabled={!actionable}
                  onClick={() => onRecordConsultation(token)}
                >
                  <ClipboardPlus /> Consult
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={!actionable}
                  onClick={() => onPrescribe(token)}
                >
                  <Pill /> Prescribe
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={!actionable}
                  onClick={() => onSendPrescription(token)}
                >
                  <Printer /> Send Rx
                </Button>
                <Button
                  size="sm"
                  disabled={busyId === token.id || token.status !== "in_consult"}
                  onClick={() => onMarkDone(token)}
                >
                  <Check /> Mark done
                </Button>
              </div>
            </CardContent>
          </Card>
        );
      })}
    </div>
  );
}
