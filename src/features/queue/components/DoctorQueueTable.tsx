import { format } from "date-fns";
import { Link } from "react-router-dom";
import { Pill, Printer } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/shared/components/ui/table";
import type { VisitToken } from "../schemas/queueSchema";
import { QueueStatusBadge } from "./QueueStatusBadge";

interface DoctorQueueTableProps {
  tokens: VisitToken[];
  busyId: number | null;
  onMarkDone: (token: VisitToken) => void;
  onRecordConsultation: (token: VisitToken) => void;
  onPrescribe: (token: VisitToken) => void;
  onSendPrescription: (token: VisitToken) => void;
}

export function DoctorQueueTable({
  tokens,
  busyId,
  onMarkDone,
  onRecordConsultation,
  onPrescribe,
  onSendPrescription,
}: DoctorQueueTableProps) {
  return (
    <div className="max-h-[65vh] overflow-y-auto">
      <Table className="[&_td]:h-10 [&_th]:h-10">
        <TableHeader>
          <TableRow>
            <TableHead className="w-28">Token</TableHead>
            <TableHead>Patient</TableHead>
            <TableHead className="w-32">Status</TableHead>
            <TableHead className="w-24">Called</TableHead>
            <TableHead className="w-64 text-right">Actions</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {tokens.length === 0 ? (
            <TableRow>
              <TableCell colSpan={5} className="h-24 text-center text-muted-foreground">
                No tokens for this date.
              </TableCell>
            </TableRow>
          ) : (
            tokens.map((token) => (
              <TableRow
                key={token.id}
                className={token.status === "in_consult" ? "bg-primary/5" : undefined}
              >
                <TableCell className="font-semibold tabular-nums">{token.tokenLabel}</TableCell>
                <TableCell>
                  <span className="font-medium">{token.patientName}</span>
                  <span className="ml-2 text-xs text-muted-foreground">Visit #{token.visitId}</span>
                </TableCell>
                <TableCell>
                  <QueueStatusBadge status={token.status} />
                </TableCell>
                <TableCell className="tabular-nums text-muted-foreground">
                  {token.calledAt ? format(new Date(token.calledAt), "h:mm a") : "—"}
                </TableCell>
                <TableCell>
                  <div className="flex flex-wrap items-center justify-end gap-1">
                    <Button variant="link" size="xs" asChild>
                      <Link to={`/visits/${token.visitId}`}>Open visit</Link>
                    </Button>
                    <Button
                      size="xs"
                      variant="outline"
                      disabled={token.status !== "in_consult" && token.status !== "done"}
                      onClick={() => onRecordConsultation(token)}
                    >
                      Consultation
                    </Button>
                    <Button
                      size="xs"
                      variant="outline"
                      disabled={token.status !== "in_consult" && token.status !== "done"}
                      onClick={() => onPrescribe(token)}
                    >
                      <Pill /> Prescribe
                    </Button>
                    <Button
                      size="xs"
                      variant="outline"
                      disabled={token.status !== "in_consult" && token.status !== "done"}
                      onClick={() => onSendPrescription(token)}
                    >
                      <Printer /> Send Rx
                    </Button>
                    <Button
                      size="xs"
                      disabled={busyId === token.id || token.status !== "in_consult"}
                      onClick={() => onMarkDone(token)}
                    >
                      Mark done
                    </Button>
                  </div>
                </TableCell>
              </TableRow>
            ))
          )}
        </TableBody>
      </Table>
    </div>
  );
}
