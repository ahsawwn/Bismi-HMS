import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";

import { Badge } from "@/shared/components/ui/badge";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import type { AuditLog } from "../schemas/settingsSchema";

export const auditColumns: ColumnDef<AuditLog>[] = [
  {
    accessorKey: "createdAt",
    header: ({ column }) => <DataTableColumnHeader column={column} title="When" />,
    cell: ({ row }) => format(parseISO(row.getValue<string>("createdAt")), "dd MMM yyyy, h:mm a"),
  },
  {
    accessorKey: "eventType",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Event" />,
    cell: ({ row }) => (
      <Badge variant="outline">{row.getValue<string>("eventType")}</Badge>
    ),
  },
  {
    accessorKey: "entity",
    header: "Entity",
    cell: ({ row }) => (
      <span>
        {row.getValue<string>("entity")}
        {row.original.entityId && (
          <span className="text-muted-foreground"> · {row.original.entityId}</span>
        )}
      </span>
    ),
  },
  {
    accessorKey: "summary",
    header: "Summary",
    cell: ({ row }) => row.getValue<string>("summary"),
  },
  {
    accessorKey: "actor",
    header: "Actor",
    cell: ({ row }) => row.getValue<string | null>("actor") ?? "system",
  },
];
