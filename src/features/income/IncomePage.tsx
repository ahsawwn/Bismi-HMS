import { Wallet } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";

export default function IncomePage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Income" description="Track daily incoming payments." />
      <EmptyState
        icon={Wallet}
        title="Coming soon"
        description="Income tracking will appear here."
      />
    </div>
  );
}
