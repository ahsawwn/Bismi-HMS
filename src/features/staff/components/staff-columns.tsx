import type { CellContext, ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { Pencil, UserCheck, UserX } from "lucide-react";
import { toast } from "sonner";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";
import { useDeactivateStaff, useReactivateStaff } from "../hooks/useStaff";
import type { Staff } from "../schemas/staffSchema";

function StaffRowActions({
  staff,
  onEdit,
}: {
  staff: Staff;
  onEdit: (staff: Staff) => void;
}) {
  const deactivate = useDeactivateStaff();
  const reactivate = useReactivateStaff();

  return (
    <div className="flex justify-end gap-1">
      <Button variant="ghost" size="icon-sm" aria-label={`Edit ${staff.name}`} onClick={() => onEdit(staff)}>
        <Pencil />
      </Button>
      <AlertDialog>
        <AlertDialogTrigger asChild>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={staff.active ? `Deactivate ${staff.name}` : `Reactivate ${staff.name}`}
            onClick={(event) => event.stopPropagation()}
          >
            {staff.active ? <UserX /> : <UserCheck />}
          </Button>
        </AlertDialogTrigger>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {staff.active ? "Deactivate" : "Reactivate"} {staff.name}?
            </AlertDialogTitle>
            <AlertDialogDescription>
              {staff.active
                ? "They will be hidden from future payroll months. No records are deleted."
                : "They will appear in future payroll months again."}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              disabled={deactivate.isPending || reactivate.isPending}
              onClick={() =>
                (staff.active ? deactivate : reactivate).mutate(staff.id, {
                  onSuccess: () =>
                    toast.success(staff.active ? "Staff member deactivated" : "Staff member reactivated"),
                  onError: (error) => toast.error(error.message),
                })
              }
            >
              Confirm
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}

export function createStaffColumns(
  canManage: boolean,
  onEdit: (staff: Staff) => void,
): ColumnDef<Staff>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => <span className="font-medium">{row.getValue<string>("name")}</span>,
    },
    {
      accessorKey: "role",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Role" />,
      filterFn: "arrIncludesSome",
      cell: ({ row }) => <span className="capitalize">{row.getValue<string>("role")}</span>,
    },
    {
      accessorKey: "phone",
      header: "Phone",
      cell: ({ row }) => row.getValue<string | null>("phone") ?? "—",
    },
    {
      accessorKey: "monthlySalaryPaise",
      header: ({ column }) => (
        <div className="text-right">
          <DataTableColumnHeader column={column} title="Monthly salary" />
        </div>
      ),
      cell: ({ row }) => (
        <div className="text-right tabular-nums">
          {formatMoney(row.getValue<number>("monthlySalaryPaise"))}
        </div>
      ),
    },
    {
      accessorKey: "joinedOn",
      header: "Joined",
      cell: ({ row }) => {
        const value = row.getValue<string | null>("joinedOn");
        return value ? format(parseISO(value), "dd MMM yyyy") : "—";
      },
    },
    {
      accessorKey: "active",
      header: "Status",
      cell: ({ row }) => (
        <StatusBadge status={row.getValue<boolean>("active") ? "active" : "inactive"} />
      ),
    },
    ...(canManage
      ? [{
          id: "actions",
          header: () => <span className="sr-only">Actions</span>,
          cell: (props: CellContext<Staff, unknown>) => (
            <StaffRowActions staff={props.row.original} onEdit={onEdit} />
          ),
        }]
      : []),
  ];
}
