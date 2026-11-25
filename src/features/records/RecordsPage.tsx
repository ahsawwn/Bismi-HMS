import { FolderOpen } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";

export default function RecordsPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Records" description="Digital patient and visit records." />
      <EmptyState
        icon={FolderOpen}
        title="Coming soon"
        description="Patient records will appear here."
      />
    </div>
  );
}
