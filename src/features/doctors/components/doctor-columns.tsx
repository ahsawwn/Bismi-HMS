import type { CellContext, ColumnDef } from "@tanstack/react-table";
import { CircleCheck, CircleSlash, Pencil, UserX } from "lucide-react";
import { toast } from "sonner";

import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatMoney } from "@/shared/lib/utils";
import { useDeactivateDoctor, useSetDoctorDuty } from "../hooks/useDoctors";
import type { Doctor } from "../schemas/doctorSchema";

function DoctorRowActions({ doctor, onEdit }: { doctor: Doctor; onEdit: (doctor: Doctor) => void }) {
  const deactivate = useDeactivateDoctor();
  const setDuty = useSetDoctorDuty();

  return (
    <div className="flex justify-end gap-1">
      {doctor.active && (
        <Button
          variant="ghost"
          size="sm"
          disabled={setDuty.isPending}
          aria-label={`Toggle duty for ${doctor.name}`}
          onClick={() =>
            setDuty.mutate(
              { id: doctor.id, onDuty: !doctor.onDuty },
              {
                onSuccess: () =>
                  toast.success(doctor.onDuty ? `${doctor.name} is off duty` : `${doctor.name} is on duty`),
                onError: (error) => toast.error(error.message),
              }
            )
          }
        >
          {doctor.onDuty ? <CircleSlash /> : <CircleCheck />}
          {doctor.onDuty ? "Off duty" : "On duty"}
        </Button>
      )}
      <Button variant="ghost" size="icon-sm" aria-label={`Edit ${doctor.name}`} onClick={() => onEdit(doctor)}>
        <Pencil />
      </Button>
      {doctor.active && (
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button variant="ghost" size="icon-sm" aria-label={`Deactivate ${doctor.name}`}>
              <UserX />
            </Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Deactivate {doctor.name}?</AlertDialogTitle>
              <AlertDialogDescription>
                Existing visits stay intact, but this doctor will no longer be assignable.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction
                variant="destructive"
                disabled={deactivate.isPending}
                onClick={() =>
                  deactivate.mutate(doctor.id, {
                    onSuccess: () => toast.success("Doctor deactivated"),
                    onError: (error) => toast.error(error.message),
                  })
                }
              >
                Deactivate
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      )}
    </div>
  );
}

export function createDoctorColumns(
  canManage: boolean,
  onEdit: (doctor: Doctor) => void,
): ColumnDef<Doctor>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => <span className="font-medium">{row.getValue("name")}</span>,
    },
    {
      accessorKey: "specialty",
      header: "Specialty",
      cell: ({ row }) => {
        const detail = row.original.specialtyDetail;
        const specialty = row.getValue<string | null>("specialty") ?? "—";
        return detail ? `${specialty} · ${detail}` : specialty;
      },
    },
    {
      accessorKey: "defaultFeePaise",
      header: "Default fee",
      cell: ({ row }) => formatMoney(row.getValue<number>("defaultFeePaise")),
    },
    {
      accessorKey: "onDuty",
      header: "Duty",
      filterFn: "equalsString",
      cell: ({ row }) => (
        <Badge variant={row.getValue<boolean>("onDuty") ? "default" : "secondary"}>
          {row.getValue<boolean>("onDuty") ? "On duty" : "Off duty"}
        </Badge>
      ),
    },
    {
      accessorKey: "active",
      header: "Status",
      filterFn: "equalsString",
      cell: ({ row }) => (
        <Badge variant={row.getValue<boolean>("active") ? "default" : "secondary"}>
          {row.getValue<boolean>("active") ? "Active" : "Inactive"}
        </Badge>
      ),
    },
    ...(canManage
      ? [{
          id: "actions",
          header: () => <span className="sr-only">Actions</span>,
          cell: (props: CellContext<Doctor, unknown>) => (
            <DoctorRowActions doctor={props.row.original} onEdit={onEdit} />
          ),
        }]
      : []),
  ];
}
