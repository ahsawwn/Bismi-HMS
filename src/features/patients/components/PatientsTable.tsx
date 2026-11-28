import { useState } from "react";
import { Pencil, UserRound, Users } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { hasCapability } from "@/features/auth/lib/permissions";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { AddPatientDialog } from "./AddPatientDialog";
import { createPatientColumns } from "./patients-columns";
import { EditPatientDialog } from "./EditPatientDialog";
import { usePatients } from "../hooks/usePatients";
import type { Patient } from "../schemas/patientSchema";

export function PatientsTable() {
  const patients = usePatients();
  const navigate = useNavigate();
  const { canViewBilling } = usePermissions();
  const { user } = useAuth();
  const canEdit = hasCapability(user, "desk");
  const [editing, setEditing] = useState<Patient | null>(null);

  if (patients.isError) {
    return (
      <EmptyState
        icon={Users}
        title="Could not load patients"
        description={patients.error.message}
      />
    );
  }

  if (!patients.isPending && patients.data.length === 0) {
    return (
      <EmptyState
        icon={Users}
        title="No patients yet"
        description="Register a patient to link visits, prescriptions and invoices."
        action={<AddPatientDialog />}
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex justify-end"><AddPatientDialog /></div>
      <DataTable
        columns={createPatientColumns(setEditing, canViewBilling)}
        data={patients.data ?? []}
        isLoading={patients.isPending}
        searchKey="patient.name"
        searchPlaceholder="Search patients…"
        onRowClick={(row) => navigate(`/patients/${row.patient.id}`)}
        rowActionsLabel="Patient actions"
        rowActions={(row) => [
          {
            label: "Open patient",
            icon: <UserRound />,
            onSelect: () => navigate(`/patients/${row.patient.id}`),
          },
          ...(canEdit
            ? [{
                label: "Edit patient",
                icon: <Pencil />,
                separatorBefore: true,
                onSelect: () => setEditing(row.patient),
              }]
            : []),
        ]}
      />
      {editing && (
        <EditPatientDialog patient={editing} onOpenChange={() => setEditing(null)} />
      )}
    </div>
  );
}
