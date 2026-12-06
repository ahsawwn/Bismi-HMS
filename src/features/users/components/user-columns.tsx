import type { ColumnDef } from "@tanstack/react-table";
import { format } from "date-fns";
import { KeyRound, Pencil, UserX } from "lucide-react";
import { toast } from "sonner";

import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { useDeactivateUser } from "../hooks/useUsers";
import type { User } from "../schemas/userSchema";

interface RowActionsProps {
  user: User;
  onEdit: (user: User) => void;
  onReset: (user: User) => void;
}

function UserRowActions({ user, onEdit, onReset }: RowActionsProps) {
  const deactivate = useDeactivateUser();

  return (
    <div className="flex justify-end gap-1">
      <Button variant="ghost" size="icon-sm" aria-label={`Edit ${user.username}`} onClick={() => onEdit(user)}>
        <Pencil />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={`Reset password for ${user.username}`} onClick={() => onReset(user)}>
        <KeyRound />
      </Button>
      {user.active && (
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button variant="ghost" size="icon-sm" aria-label={`Deactivate ${user.username}`}>
              <UserX />
            </Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Deactivate {user.username}?</AlertDialogTitle>
              <AlertDialogDescription>They will no longer be able to sign in. Existing records stay intact.</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction
                variant="destructive"
                disabled={deactivate.isPending}
                onClick={() =>
                  deactivate.mutate(user.id, {
                    onSuccess: () => toast.success("User deactivated"),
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

export function createUserColumns(
  onEdit: (user: User) => void,
  onReset: (user: User) => void,
): ColumnDef<User>[] {
  return [
    {
      accessorKey: "fullName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.getValue("fullName")}</p>
          <p className="text-xs text-muted-foreground">@{row.original.username}</p>
        </div>
      ),
    },
    {
      accessorKey: "role",
      header: "Role",
      filterFn: "equalsString",
      cell: ({ row }) => {
        const role = row.getValue<User["role"]>("role");
        return (
          <Badge variant={role === "admin" ? "default" : role === "reception" || role === "accountant" ? "secondary" : "outline"} className="capitalize">
            {role}
          </Badge>
        );
      },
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
    {
      accessorKey: "lastLoginAt",
      header: "Last sign-in",
      cell: ({ row }) => {
        const value = row.getValue<string | null>("lastLoginAt");
        return value ? format(new Date(value), "dd MMM yyyy, h:mm a") : "Never";
      },
    },
    {
      id: "actions",
      header: () => <span className="sr-only">Actions</span>,
      cell: ({ row }) => <UserRowActions user={row.original} onEdit={onEdit} onReset={onReset} />,
    },
  ];
}
