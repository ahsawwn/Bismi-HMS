import { useMemo, useState } from "react";
import type { ColumnDef } from "@tanstack/react-table";
import { Clock4, Pause, Play, Power } from "lucide-react";

import { formatClock, formatWorked } from "@/features/attendance/lib/time";
import { roleLabel } from "@/features/auth/lib/roles";
import type { Role } from "@/features/auth/schemas/authSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import type { ForceKind } from "../../api/oversightApi";
import type { ActiveShiftRow } from "../../schemas/oversightSchema";
import { ForceShiftDialog } from "./ForceShiftDialog";
import { useNow } from "@/shared/hooks/useNow";

export const personName = (row: { fullName: string | null; username: string | null }) =>
  row.fullName?.trim() || row.username || "Unknown";

export const roleName = (role: string | null) => (role ? roleLabel(role as Role) : "—");

type Pending = { kind: ForceKind; row: ActiveShiftRow } | null;

/** Open and paused shifts with a live worked clock and admin overrides. */
export function ActiveShiftsSection({
  rows, isLoading, fetchedAt,
}: {
  rows: ActiveShiftRow[];
  isLoading: boolean;
  fetchedAt: number;
}) {
  const [pending, setPending] = useState<Pending>(null);
  const now = useNow();
  const columns = useMemo<ColumnDef<ActiveShiftRow>[]>(() => {
    const live = (row: ActiveShiftRow) =>
      row.workedMinutes + (row.runningSince ? Math.max(0, Math.floor((now - fetchedAt) / 60_000)) : 0);
    return [
      { id: "name", accessorFn: personName, header: "User" },
      { id: "role", accessorFn: (row) => roleName(row.role), header: "Role" },
      { accessorKey: "shiftType", header: "Shift", cell: ({ row }) => <span className="capitalize">{row.original.shiftType}</span> },
      { id: "opened", header: "Opened", cell: ({ row }) => <span className="tabular">{formatClock(row.original.openedAt)}</span> },
      { id: "worked", header: "Worked", cell: ({ row }) => <span className="tabular">{formatWorked(live(row.original))}</span> },
      {
        accessorKey: "status",
        header: "Status",
        cell: ({ row }) => (
          <Badge variant={row.original.status === "open" ? "default" : "outline"}>
            {row.original.status === "open" ? "Active" : `Paused${row.original.pausedBy ? ` by ${row.original.pausedBy}` : ""}`}
          </Badge>
        ),
      },
      {
        id: "actions",
        header: () => <span className="sr-only">Actions</span>,
        cell: ({ row }) => (
          <div className="flex justify-end gap-1.5">
            {row.original.status === "open" ? (
              <Button size="sm" variant="outline" onClick={() => setPending({ kind: "pause", row: row.original })}>
                <Pause /> Force Pause
              </Button>
            ) : (
              <Button size="sm" variant="outline" onClick={() => setPending({ kind: "resume", row: row.original })}>
                <Play /> Force Resume
              </Button>
            )}
            <Button size="sm" variant="outline" onClick={() => setPending({ kind: "close", row: row.original })}>
              <Power /> Force Close
            </Button>
          </div>
        ),
      },
    ];
  }, [now, fetchedAt]);

  return (
    <section className="space-y-3" aria-labelledby="active-shifts-title">
      <h2 id="active-shifts-title" className="text-lg font-semibold">Active shifts</h2>
      {!isLoading && rows.length === 0 ? (
        <EmptyState icon={Clock4} title="No shifts open" description="Nobody is on a shift right now." />
      ) : (
        <DataTable columns={columns} data={rows} isLoading={isLoading} />
      )}
      {pending && (
        <ForceShiftDialog
          kind={pending.kind}
          shiftId={pending.row.shiftId}
          name={personName(pending.row)}
          onClose={() => setPending(null)}
        />
      )}
    </section>
  );
}
