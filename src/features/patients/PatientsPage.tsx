import { PageHeader } from "@/shared/components/layout/PageHeader";
import { PatientsTable } from "./components/PatientsTable";

export default function PatientsPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Patients"
        description="Patient registry with visit history, prescriptions, labs and invoices."
      />
      <PatientsTable />
    </div>
  );
}
