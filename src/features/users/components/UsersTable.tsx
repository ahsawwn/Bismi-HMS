import { useState } from "react";
import { Users } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { AddUserDialog } from "./AddUserDialog";
import { EditUserDialog } from "./EditUserDialog";
import { ResetPasswordDialog } from "./ResetPasswordDialog";
import { createUserColumns } from "./user-columns";
import { useUsers } from "../hooks/useUsers";
import type { User } from "../schemas/userSchema";

export function UsersTable() {
  const users = useUsers();
  const [editing, setEditing] = useState<User | null>(null);
  const [resetting, setResetting] = useState<User | null>(null);
  const columns = createUserColumns(setEditing, setResetting);

  if (users.isError) {
    return <EmptyState icon={Users} title="Could not load users" description={users.error.message} />;
  }

  return (
    <div className="space-y-4">
      <div className="flex justify-end"><AddUserDialog /></div>
      <DataTable
        columns={columns}
        data={users.data ?? []}
        isLoading={users.isPending}
        searchKey="fullName"
        searchPlaceholder="Search users…"
        facetedFilters={[
          {
            columnId: "role",
            title: "Role",
            options: [
              { label: "Admin", value: "admin" },
              { label: "Reception", value: "reception" },
              { label: "Doctor", value: "doctor" },
              { label: "Lab", value: "lab" },
              { label: "Pharmacy", value: "pharmacy" },
              { label: "Accountant", value: "accountant" },
              { label: "Nurse", value: "nurse" },
              { label: "Cleaner", value: "cleaner" },
            ],
          },
        ]}
      />
      {editing && <EditUserDialog user={editing} onOpenChange={() => setEditing(null)} />}
      {resetting && <ResetPasswordDialog user={resetting} onOpenChange={() => setResetting(null)} />}
    </div>
  );
}
