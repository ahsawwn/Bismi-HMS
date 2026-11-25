import { useState } from "react";
import { Stethoscope } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { AddDoctorDialog } from "./AddDoctorDialog";
import { createDoctorColumns } from "./doctor-columns";
import { EditDoctorDialog } from "./EditDoctorDialog";
import { useDoctors } from "../hooks/useDoctors";
import type { Doctor } from "../schemas/doctorSchema";

export function DoctorsTable() {
  const doctors = useDoctors();
  const [editing, setEditing] = useState<Doctor | null>(null);
  const columns = createDoctorColumns(setEditing);

  if (doctors.isError) {
    return <EmptyState icon={Stethoscope} title="Could not load doctors" description={doctors.error.message} />;
  }

  if (!doctors.isPending && doctors.data?.length === 0) {
    return (
      <EmptyState
        icon={Stethoscope}
        title="No doctors yet"
        description="Add a doctor to assign consultations during visits."
        action={<AddDoctorDialog />}
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex justify-end"><AddDoctorDialog /></div>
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
