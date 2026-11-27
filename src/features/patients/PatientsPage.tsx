import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { PatientsTable } from "./components/PatientsTable";

export default function PatientsPage() {
  const { canViewBilling } = usePermissions();
  return (
    <div className="space-y-6">
      <PageHeader
        title="Patients"
        description={
          canViewBilling
            ? "Patient registry with visit history, prescriptions, labs and invoices."
            : "Patient registry with visit history, prescriptions and labs."
        }
      />
      <PatientsTable />
    </div>
  );
}
