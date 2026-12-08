import { DataTable } from "@/shared/components/data-table/DataTable";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import type { StaffTask } from "../schemas/taskSchema";
import { STATUS_LABELS } from "../lib/taskLabels";
import { taskColumns } from "./taskColumns";

const ACTIVE = new Set(["open", "assigned", "in_progress"]);

/** Row click opens the detail; the context menu carries Cancel / Reassign. */
export function TaskTable({
  rows,
  isLoading,
  onOpen,
  onCancel,
  onReassign,
}: {
  rows: StaffTask[];
  isLoading: boolean;
  onOpen: (task: StaffTask) => void;
  onCancel: (task: StaffTask) => void;
  onReassign: (task: StaffTask) => void;
}) {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  return (
    <DataTable
      columns={taskColumns}
      data={rows}
      isLoading={isLoading}
      searchKey="title"
      searchPlaceholder="Search tasks…"
      facetedFilters={[
        {
          columnId: "status",
          title: "Status",
          options: Object.entries(STATUS_LABELS).map(([value, label]) => ({ value, label })),
        },
        {
          columnId: "priority",
          title: "Priority",
          options: ["urgent", "normal", "low"].map((value) => ({ value, label: value[0].toUpperCase() + value.slice(1) })),
        },
      ]}
      onRowClick={onOpen}
      rowActions={(task) => {
        const active = ACTIVE.has(task.status);
        return [
          { label: "View detail", onSelect: () => onOpen(task) },
          ...(active && (isAdmin || task.createdBy === user?.id)
            ? [{ label: "Cancel task", onSelect: () => onCancel(task), destructive: true }]
            : []),
          ...(active && isAdmin ? [{ label: "Reassign…", onSelect: () => onReassign(task) }] : []),
        ];
      }}
    />
  );
}
