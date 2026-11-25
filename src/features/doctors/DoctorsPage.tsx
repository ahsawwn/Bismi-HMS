import { PageHeader } from "@/shared/components/layout/PageHeader";
import { DoctorsTable } from "./components/DoctorsTable";

export default function DoctorsPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Doctors"
        description="Manage the doctor catalog and default consultation fees."
      />
      <DoctorsTable />
    </div>
  );
}
