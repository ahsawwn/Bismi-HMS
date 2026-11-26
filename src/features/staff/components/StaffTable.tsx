import { useState } from "react";
import { UsersRound } from "lucide-react";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { DataTable } from "@/shared/components/data-table/DataTable";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { AddStaffDialog } from "./AddStaffDialog";
import { createStaffColumns } from "./staff-columns";
import { EditStaffDialog } from "./EditStaffDialog";
import { useStaff } from "../hooks/useStaff";
import { STAFF_ROLES, type Staff } from "../schemas/staffSchema";

const roleFilter: FacetedFilterConfig = {
  columnId: "role",
  title: "Role",
  options: STAFF_ROLES.map((role) => ({
    label: role.charAt(0).toUpperCase() + role.slice(1),
    value: role,
  })),
};

export function StaffTable() {
  const staff = useStaff();
  const auth = useAuthStatus();
  const [editing, setEditing] = useState<Staff | null>(null);
  const canManage = auth.data?.currentUser?.role === "admin";
  const columns = createStaffColumns(canManage, setEditing);

  if (staff.isError) {
    return <EmptyState icon={UsersRound} title="Could not load staff" description={staff.error.message} />;
  }

  if (!staff.isPending && staff.data?.length === 0) {
    return (
      <EmptyState
        icon={UsersRound}
        title="No staff yet"
        description={canManage ? "Add a staff member to start recording payroll." : "Ask an administrator to add staff."}
        action={canManage ? <AddStaffDialog /> : undefined}
      />
    );
  }

  return (
    <div className="space-y-4">
      {canManage && (
        <div className="flex justify-end"><AddStaffDialog /></div>
      )}
      <DataTable
        columns={columns}
        data={staff.data ?? []}
        isLoading={staff.isPending}
        searchKey="name"
        searchPlaceholder="Search staff…"
        facetedFilters={[roleFilter]}
      />
      {editing && <EditStaffDialog staff={editing} onOpenChange={() => setEditing(null)} />}
    </div>
  );
}
