import { PageHeader } from "@/shared/components/layout/PageHeader";
import { UsersTable } from "./components/UsersTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function UsersPage() {
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Users"
        description="Manage staff accounts, roles, and passwords."
      />
      <UsersTable />
    </PageContainer>
  );
}
