import { PageHeader } from "@/shared/components/layout/PageHeader";
import { StaffTable } from "./components/StaffTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function StaffPage() {
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Staff"
        description="Manage employees and their monthly salaries. Staff are never deleted, only deactivated."
      />
      <StaffTable />
    </PageContainer>
  );
}
