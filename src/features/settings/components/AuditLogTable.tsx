import { ScrollText } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { auditColumns } from "./audit-columns";
import { useAuditLog } from "../hooks/useSettings";

export function AuditLogTable() {
  const audit = useAuditLog();

  if (!audit.isPending && audit.data?.length === 0) {
    return (
      <EmptyState
        icon={ScrollText}
        title="No audit events yet"
        description="High-impact actions such as settings changes, backups, restores and invoice issues appear here."
      />
    );
  }

  return (
    <DataTable
      columns={auditColumns}
      data={audit.data ?? []}
      isLoading={audit.isPending}
      searchKey="summary"
      searchPlaceholder="Search audit log…"
    />
  );
}
