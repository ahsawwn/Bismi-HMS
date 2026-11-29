import { format } from "date-fns";
import { Check, ClipboardPlus, Droplets, PhoneCall, Pill, Printer } from "lucide-react";

import type { Role } from "@/features/auth/schemas/authSchema";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import type { VisitToken } from "../schemas/queueSchema";
import { QueueStatusBadge } from "./QueueStatusBadge";
import { QueueTokenMenu } from "./QueueTokenMenu";

interface DoctorQueueCardsProps {
  tokens: VisitToken[];
  role: Role | undefined;
  busyId: number | null;
  onRecall: (token: VisitToken) => void;
  onMarkDone: (token: VisitToken) => void;
  onRecordConsultation: (token: VisitToken) => void;
  onPrescribe: (token: VisitToken) => void;
  onRecordIv: (token: VisitToken) => void;
  onSendPrescription: (token: VisitToken) => void;
}

/** Thumb-first queue for a doctor with the patient standing in front of them. */
export function DoctorQueueCards({
  tokens,
  role,
  busyId,
  onRecall,
  onMarkDone,
  onRecordConsultation,
  onPrescribe,
  onRecordIv,
  onSendPrescription,
}: DoctorQueueCardsProps) {
  const menuRole = role === "admin" ? "doctor" : role;
  if (tokens.length === 0) {
    return (
      <p className="p-6 text-center text-sm text-muted-foreground">No tokens for this date.</p>
    );
  }

  return (
    <div className="space-y-3 p-3">
      {tokens.map((token) => {
        const actionable = token.status === "in_consult" || token.status === "done";
        return (
          <QueueTokenMenu
            key={token.id}
            token={token}
            role={menuRole}
            busy={busyId === token.id}
            onAction={(action) => {
              if (action === "recall") onRecall(token);
              if (action === "done") onMarkDone(token);
            }}
          >
            <Card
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
                    className="h-11"
                    disabled={token.status !== "in_consult"}
                    onClick={() => onRecall(token)}
                  >
                    <PhoneCall /> Recall
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11"
                    disabled={!actionable}
                    onClick={() => onRecordConsultation(token)}
                  >
                    <ClipboardPlus /> Consult
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11"
                    disabled={!actionable}
                    onClick={() => onPrescribe(token)}
                  >
                    <Pill /> Prescribe
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11"
                    disabled={!actionable}
                    onClick={() => onRecordIv(token)}
                  >
                    <Droplets /> Record IV
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11"
                    disabled={!actionable}
                    onClick={() => onSendPrescription(token)}
                  >
                    <Printer /> Send Rx
                  </Button>
                  <Button
                    size="sm"
                    className="col-span-2 h-11"
                    disabled={busyId === token.id || token.status !== "in_consult"}
                    onClick={() => onMarkDone(token)}
                  >
                    <Check /> Mark done
                  </Button>
                </div>
              </CardContent>
            </Card>
          </QueueTokenMenu>
        );
      })}
    </div>
  );
}
