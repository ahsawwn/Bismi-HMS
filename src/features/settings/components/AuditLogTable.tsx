import { useState } from "react";
import { ScrollText } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { useAuditLog } from "../hooks/useSettings";
import type { AuditFilter } from "../schemas/settingsSchema";
import { AuditLogFilters } from "./AuditLogFilters";
import { auditColumns } from "./audit-columns";

export function AuditLogTable() {
  const [filter, setFilter] = useState<AuditFilter>({});
  const audit = useAuditLog(Object.keys(filter).length > 0 ? filter : undefined);

  if (audit.isError) {
    return (
      <EmptyState
        icon={ScrollText}
        title="Could not load the audit log"
        description={audit.error.message}
      />
    );
  }

  const filtered = Object.keys(filter).length > 0;

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader className="pb-3">
          <CardTitle className="text-base">Filter events</CardTitle>
        </CardHeader>
        <CardContent>
          <AuditLogFilters
            value={filter}
            onApply={setFilter}
            onClear={() => setFilter({})}
          />
        </CardContent>
      </Card>

      {!audit.isPending && audit.data?.length === 0 ? (
        <EmptyState
          icon={ScrollText}
          title={filtered ? "No matching events" : "No audit events yet"}
          description={
            filtered
              ? "Try a wider date range or fewer filters."
              : "High-impact actions such as settings changes, backups, restores and invoice issues appear here."
          }
        />
      ) : (
        <DataTable
          columns={auditColumns}
          data={audit.data ?? []}
          isLoading={audit.isPending}
          searchKey="summary"
          searchPlaceholder="Search loaded events…"
        />
      )}
    </div>
  );
}
