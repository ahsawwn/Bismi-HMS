import { useState } from "react";
import { Stethoscope } from "lucide-react";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { AddDoctorDialog } from "./AddDoctorDialog";
import { createDoctorColumns } from "./doctor-columns";
import { EditDoctorDialog } from "./EditDoctorDialog";
import { useDoctors } from "../hooks/useDoctors";
import type { Doctor } from "../schemas/doctorSchema";

export function DoctorsTable() {
  const doctors = useDoctors();
  const auth = useAuthStatus();
  const [editing, setEditing] = useState<Doctor | null>(null);
  const canManage = auth.data?.currentUser?.role === "admin";
  const columns = createDoctorColumns(canManage, setEditing);

  if (doctors.isError) {
    return <EmptyState icon={Stethoscope} title="Could not load doctors" description={doctors.error.message} />;
  }

  if (!doctors.isPending && doctors.data?.length === 0) {
    return (
      <EmptyState
        icon={Stethoscope}
        title="No doctors yet"
        description={canManage ? "Add a doctor to assign consultations during visits." : "Ask an administrator to add doctors."}
        action={canManage ? <AddDoctorDialog /> : undefined}
      />
    );
  }

  return (
    <div className="space-y-4">
      {canManage && <div className="flex justify-end"><AddDoctorDialog /></div>}
      <DataTable
        columns={columns}
        data={doctors.data ?? []}
        isLoading={doctors.isPending}
        searchKey="name"
        searchPlaceholder="Search doctors…"
      />
      {editing && <EditDoctorDialog doctor={editing} onOpenChange={() => setEditing(null)} />}
    </div>
  );
}
