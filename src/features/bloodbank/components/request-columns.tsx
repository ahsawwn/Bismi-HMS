import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import type { RowContextAction } from "@/shared/components/ui/row-context-menu";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { componentLabel, label, localStamp, statusKind, urgencyKind } from "../lib/bloodbank";
import type { BloodRequest } from "../schemas/bloodbankSchema";
import { ActionsMenu } from "./ActionsMenu";

export function requestColumns(actions: (row: BloodRequest) => RowContextAction[]): ColumnDef<BloodRequest>[] {
  return [
    {
      accessorKey: "patientName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.original.patientName}</p>
          <p className="text-xs text-muted-foreground">
            {row.original.patientBloodGroup ?? "Group not recorded"}
            {row.original.tokenLabel && ` · ${row.original.tokenLabel}`} · Visit #{row.original.visitId}
          </p>
        </div>
      ),
    },
    {
      id: "component",
      header: "Request",
      cell: ({ row }) => (
        <div className="tabular">
          <p>{row.original.unitsRequested} × {componentLabel(row.original.component)}</p>
          <p className="text-xs text-muted-foreground">{row.original.indication ?? "—"}</p>
        </div>
      ),
    },
    {
      accessorKey: "urgency",
      header: "Urgency",
      cell: ({ row }) => <StatusBadge status={urgencyKind(row.original.urgency)} label={row.original.urgency} />,
    },
    {
      id: "progress",
      header: "Units",
      cell: ({ row }) => {
        const r = row.original;
        return (
          <span className="tabular text-xs">
            {r.matchedCount} matched · {r.verifiedCount} verified · {r.issuedCount} issued · {r.transfusedCount} given
          </span>
        );
      },
    },
    {
      accessorKey: "status",
      header: "Status",
      cell: ({ row }) => <StatusBadge status={statusKind(row.original.status)} label={label(row.original.status)} />,
    },
    {
      accessorKey: "requestedAt",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Requested" />,
      cell: ({ row }) => (
        <div className="text-xs">
          <p className="tabular">{localStamp(row.original.requestedAt)}</p>
          <p className="text-muted-foreground">{row.original.requestedByName}</p>
        </div>
      ),
    },
    {
      id: "actions",
      cell: ({ row }) => <ActionsMenu actions={actions(row.original)} label={`Actions for request ${row.original.id}`} />,
    },
  ];
}
