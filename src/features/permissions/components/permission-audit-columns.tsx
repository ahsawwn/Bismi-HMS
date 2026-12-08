import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import { roleLabel } from "../lib/permissionLabels";
import type { PermissionAuditEntry } from "../schemas/permissionSchema";

export const permissionAuditColumns: ColumnDef<PermissionAuditEntry>[] = [
  {
    accessorKey: "createdAt",
    header: ({ column }) => <DataTableColumnHeader column={column} title="When (UTC)" />,
    cell: ({ row }) => <span className="tabular">{row.original.createdAt}</span>,
  },
  { accessorKey: "actorName", header: "Actor" },
  {
    accessorKey: "action",
    header: "Action",
    cell: ({ row }) => (
      <Badge variant={row.original.action === "revoked" ? "destructive" : "secondary"}>{row.original.action}</Badge>
    ),
  },
  {
    id: "target",
    header: "Affected",
    cell: ({ row }) =>
      row.original.role ? `All ${roleLabel(row.original.role)} users` : (row.original.userName ?? "—"),
  },
  { accessorKey: "displayName", header: "Permission" },
  { accessorKey: "notes", header: "Notes", cell: ({ row }) => row.original.notes ?? "" },
];
