import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { AddPatientButton } from "./components/AddPatientButton";
import { PatientsTable } from "./components/PatientsTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function PatientsPage() {
  const { canViewBilling } = usePermissions();
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Patients"
        description={
          canViewBilling
            ? "Patient registry with visit history, prescriptions, labs and invoices."
            : "Patient registry with visit history, prescriptions and labs."
        }
        action={<AddPatientButton />}
      />
      <PatientsTable />
    </PageContainer>
  );
}
