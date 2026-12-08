import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { STATUS_KIND, STATUS_LABELS, contextLabel, formatStamp, targetLabel } from "../lib/taskLabels";
import type { StaffTask } from "../schemas/taskSchema";

export function PriorityBadge({ priority }: { priority: StaffTask["priority"] }) {
  if (priority === "urgent") return <Badge variant="destructive">Urgent</Badge>;
  return <Badge variant="outline" className="capitalize">{priority}</Badge>;
}

export const taskColumns: ColumnDef<StaffTask>[] = [
  {
    accessorKey: "createdAt",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Created" />,
    cell: ({ row }) => (
      <div className="grid">
        <span className="tabular">{formatStamp(row.original.createdAt)}</span>
        <span className="text-xs text-muted-foreground">{row.original.createdByName}</span>
      </div>
    ),
  },
  {
    accessorKey: "title",
    header: "Title",
    cell: ({ row }) => {
      const context = contextLabel(row.original);
      return (
        <div className="grid max-w-80">
          <span className="font-medium">{row.original.title}</span>
          {context && <span className="truncate text-xs text-muted-foreground">{context}</span>}
        </div>
      );
    },
  },
  { id: "target", accessorFn: targetLabel, header: "Target" },
  {
    accessorKey: "priority",
    header: "Priority",
    cell: ({ row }) => <PriorityBadge priority={row.original.priority} />,
    filterFn: (row, id, value: string[]) => value.includes(String(row.getValue(id))),
  },
  {
    accessorKey: "status",
    header: "Status",
    cell: ({ row }) => (
      <StatusBadge status={STATUS_KIND[row.original.status]} label={STATUS_LABELS[row.original.status]} />
    ),
    filterFn: (row, id, value: string[]) => value.includes(String(row.getValue(id))),
  },
  {
    id: "assigned",
    accessorFn: (task) => task.assignedToName ?? "",
    header: "Assigned to",
    cell: ({ row }) => row.original.assignedToName ?? <span className="text-muted-foreground">—</span>,
  },
];
