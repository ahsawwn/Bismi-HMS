import { PageHeader } from "@/shared/components/layout/PageHeader";
import { UsersTable } from "./components/UsersTable";

export default function UsersPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Users"
        description="Manage staff accounts, roles, and passwords."
      />
      <UsersTable />
    </div>
  );
}
