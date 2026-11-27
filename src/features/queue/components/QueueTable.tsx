import { format } from "date-fns";
import { Link } from "react-router-dom";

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

interface QueueTableProps {
  tokens: VisitToken[];
  canManage: boolean;
  busyId: number | null;
  onSkip: (token: VisitToken) => void;
  onCancel: (token: VisitToken) => void;
}

function formatTime(value: string | null): string {
  return value ? format(new Date(value), "h:mm a") : "—";
}

export function QueueTable({ tokens, canManage, busyId, onSkip, onCancel }: QueueTableProps) {
  return (
    <div className="max-h-[65vh] overflow-y-auto">
      <Table className="[&_td]:h-10 [&_th]:h-10">
        <TableHeader>
          <TableRow>
            <TableHead className="w-28">Token</TableHead>
            <TableHead>Patient</TableHead>
            <TableHead>Doctor</TableHead>
            <TableHead className="w-32">Status</TableHead>
            <TableHead className="w-24">Called</TableHead>
            <TableHead className="w-56 text-right">Actions</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {tokens.length === 0 ? (
            <TableRow>
              <TableCell colSpan={6} className="h-24 text-center text-muted-foreground">
                No tokens for this date and doctor.
              </TableCell>
            </TableRow>
          ) : (
            tokens.map((token) => {
              const busy = busyId === token.id;
              const isWaiting = token.status === "waiting";
              const canCancel = token.status === "waiting" || token.status === "in_consult";
              return (
                <TableRow key={token.id}>
                  <TableCell className="font-semibold tabular-nums">{token.tokenLabel}</TableCell>
                  <TableCell>
                    <span className="font-medium">{token.patientName}</span>
                    <span className="ml-2 text-xs text-muted-foreground">Visit #{token.visitId}</span>
                  </TableCell>
                  <TableCell>{token.doctorName}</TableCell>
                  <TableCell>
                    <QueueStatusBadge status={token.status} />
                  </TableCell>
                  <TableCell className="tabular-nums text-muted-foreground">
                    {formatTime(token.calledAt)}
                  </TableCell>
                  <TableCell>
                    <div className="flex flex-wrap items-center justify-end gap-1">
                      <Button variant="link" size="xs" asChild>
                        <Link to={`/visits/${token.visitId}`}>Open visit</Link>
                      </Button>
                      {canManage && (
                        <>
                          <Button
                            variant="outline"
                            size="xs"
                            disabled={busy || !isWaiting}
                            onClick={() => onSkip(token)}
                          >
                            Skip
                          </Button>
                          <Button
                            variant="outline"
                            size="xs"
                            disabled={busy || !canCancel}
                            onClick={() => onCancel(token)}
                          >
                            Cancel
                          </Button>
                        </>
                      )}
                    </div>
                  </TableCell>
                </TableRow>
              );
            })
          )}
        </TableBody>
      </Table>
    </div>
  );
}
