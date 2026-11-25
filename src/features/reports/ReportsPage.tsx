import { BarChart3 } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";

export default function ReportsPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Reports" description="Income and expense summaries." />
      <EmptyState
        icon={BarChart3}
        title="Coming soon"
        description="Reports will appear here."
      />
    </div>
  );
}
