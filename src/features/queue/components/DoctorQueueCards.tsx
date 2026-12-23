import { format } from "date-fns";
import { Check, ClipboardPlus, Droplets, PhoneCall, Pill, Printer, Ticket } from "lucide-react";
import { Link } from "react-router-dom";

import type { Role } from "@/features/auth/schemas/authSchema";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { cn } from "@/shared/lib/utils";
import type { TokenStatus, VisitToken } from "../schemas/queueSchema";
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

const ORDER: Record<TokenStatus, number> = { in_consult: 0, waiting: 1, skipped: 2, done: 3, cancelled: 4 };

/** One card per token, active patients first, with every action on the card. */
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
    const hint = "Patients appear here as soon as reception issues a token.";
    return <EmptyState icon={Ticket} title="No tokens for this date" description={hint} />;
  }

  return (
    <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
      {[...tokens].sort((a, b) => ORDER[a.status] - ORDER[b.status]).map((token) => {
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
              className={cn("p-5", token.status === "in_consult" && "border-primary/50 ring-2 ring-primary/15")}
            >
              <CardContent className="space-y-4">
                <div className="flex items-start justify-between gap-3">
                  <div className="flex min-w-0 items-center gap-3">
                    <div className="flex h-12 min-w-14 shrink-0 items-center justify-center rounded-lg bg-primary/10 px-2 text-base font-semibold text-primary tabular">
                      {token.tokenLabel}
                    </div>
                    <div className="min-w-0">
                      <p className="truncate text-base font-semibold">{token.patientName}</p>
                      <Link
                        to={`/visits/${token.visitId}`}
                        className="text-xs text-muted-foreground hover:text-primary hover:underline"
                      >
                        Open visit #{token.visitId}
                      </Link>
                    </div>
                  </div>
                  <QueueStatusBadge status={token.status} />
                </div>
                <p className="text-xs text-muted-foreground">
                  {token.calledAt ? `Called ${format(new Date(token.calledAt), "h:mm a")}` : "Waiting to be called"}
                </p>
                <div className="grid grid-cols-2 gap-2">
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11 sm:h-10 sm:pointer-coarse:h-11"
                    disabled={token.status !== "in_consult"}
                    onClick={() => onRecall(token)}
                  >
                    <PhoneCall /> Recall
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11 sm:h-10 sm:pointer-coarse:h-11"
                    disabled={!actionable}
                    onClick={() => onRecordConsultation(token)}
                  >
                    <ClipboardPlus /> Consult
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11 sm:h-10 sm:pointer-coarse:h-11"
                    disabled={!actionable}
                    onClick={() => onPrescribe(token)}
                  >
                    <Pill /> Prescribe
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11 sm:h-10 sm:pointer-coarse:h-11"
                    disabled={!actionable}
                    onClick={() => onRecordIv(token)}
                  >
                    <Droplets /> Record IV
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-11 sm:h-10 sm:pointer-coarse:h-11"
                    disabled={!actionable}
                    onClick={() => onSendPrescription(token)}
                  >
                    <Printer /> Send Rx
                  </Button>
                  <Button
                    size="sm"
                    className="h-11 sm:h-10 sm:pointer-coarse:h-11"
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
