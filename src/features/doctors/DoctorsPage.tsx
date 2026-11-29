import { PageHeader } from "@/shared/components/layout/PageHeader";
import { DoctorsTable } from "./components/DoctorsTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function DoctorsPage() {
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Doctors"
        description="Manage the doctor catalog and default consultation fees."
      />
      <DoctorsTable />
    </PageContainer>
  );
}
