import { LayoutDashboard } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";

export default function DashboardPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Dashboard" description="A daily overview of the hospital." />
      <EmptyState
        icon={LayoutDashboard}
        title="Coming soon"
        description="Dashboard insights will appear here."
      />
    </div>
  );
}
