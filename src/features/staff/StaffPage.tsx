import { PageHeader } from "@/shared/components/layout/PageHeader";
import { StaffTable } from "./components/StaffTable";

export default function StaffPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Staff"
        description="Manage employees and their monthly salaries. Staff are never deleted, only deactivated."
      />
      <StaffTable />
    </div>
  );
}
