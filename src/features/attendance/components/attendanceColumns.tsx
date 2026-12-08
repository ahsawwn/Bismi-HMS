import type { ColumnDef } from "@tanstack/react-table";
import { KeyRound } from "lucide-react";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatClock, formatWorked } from "../lib/time";
import { dutyStatus, type RosterRow } from "../schemas/attendanceSchema";

const STATUS_BADGE = {
  "on-duty": { status: "active", label: "On duty" },
  "checked-out": { status: "finalized", label: "Checked out" },
  absent: { status: "inactive", label: "Not in" },
} as const;

export interface IssuerContext {
  currentUserId: number | null;
  isAdmin: boolean;
  /** OTPs are a fallback: only while QR attendance is off or its OTP fallback is on. */
  otpAllowed: boolean;
}

/**
 * Codes go to anyone who has not checked out yet. Reception never issues to
 * itself (another receptionist or an admin must); admin may. Mirrors
 * `otp_service::ensure_may_issue`.
 */
export function canIssueOtp(row: RosterRow, issuer: IssuerContext): boolean {
  if (!issuer.otpAllowed || dutyStatus(row.attendance) === "checked-out") return false;
  return issuer.isAdmin || row.userId !== issuer.currentUserId;
}

export function attendanceColumns(
  onIssue: (row: RosterRow) => void,
  issuer: IssuerContext,
): ColumnDef<RosterRow>[] {
  return [
    {
      accessorKey: "fullName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Staff" />,
      cell: ({ row }) => (
        <div className="min-w-0">
          <p className="truncate font-medium">{row.original.fullName}</p>
          <p className="truncate text-xs text-muted-foreground">
            {row.original.roleLabel} · {row.original.username}
          </p>
        </div>
      ),
    },
    {
      id: "checkIn",
      header: "Check-in",
      cell: ({ row }) => (
        <span className="tabular">{formatClock(row.original.attendance?.checkInAt ?? null)}</span>
      ),
    },
    {
      id: "checkOut",
      header: "Check-out",
      cell: ({ row }) => (
        <span className="tabular">{formatClock(row.original.attendance?.checkOutAt ?? null)}</span>
      ),
    },
    {
      id: "worked",
      header: "Worked",
      cell: ({ row }) => (
        <span className="tabular">
          {formatWorked(row.original.attendance?.workedMinutes ?? null)}
        </span>
      ),
    },
    {
      id: "status",
      accessorFn: (row) => dutyStatus(row.attendance),
      header: "Status",
      filterFn: (row, id, value: string[]) => value.includes(row.getValue(id)),
      cell: ({ row }) => {
        const badge = STATUS_BADGE[dutyStatus(row.original.attendance)];
        return <StatusBadge status={badge.status} label={badge.label} />;
      },
    },
    {
      id: "actions",
      header: () => <span className="sr-only">Actions</span>,
      cell: ({ row }) =>
        canIssueOtp(row.original, issuer) ? (
          <Button
            size="sm"
            variant="outline"
            className="h-9"
            onClick={(event) => {
              event.stopPropagation();
              onIssue(row.original);
            }}
          >
            <KeyRound aria-hidden="true" /> Generate OTP
          </Button>
        ) : null,
    },
  ];
}
