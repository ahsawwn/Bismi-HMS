import { useState } from "react";

import { useUsers } from "@/features/users/hooks/useUsers";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { usePermissionAudit, usePermissionCatalogue } from "../hooks/usePermissionAdmin";
import type { PermissionAuditFilter } from "../schemas/permissionSchema";
import { permissionAuditColumns } from "./permission-audit-columns";

const ALL = "all";

export function PermissionAuditTable() {
  const [filter, setFilter] = useState<PermissionAuditFilter>({});
  const audit = usePermissionAudit(filter);
  const users = useUsers();
  const catalogue = usePermissionCatalogue();
  const set = (patch: Partial<PermissionAuditFilter>) => setFilter((current) => ({ ...current, ...patch }));

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap gap-2">
        <Select value={filter.userId ? String(filter.userId) : ALL} onValueChange={(v) => set({ userId: v === ALL ? undefined : Number(v) })}>
          <SelectTrigger className="w-52" aria-label="User"><SelectValue /></SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>All users</SelectItem>
            {(users.data ?? []).map((u) => <SelectItem key={u.id} value={String(u.id)}>{u.fullName}</SelectItem>)}
          </SelectContent>
        </Select>
        <Select value={filter.permission ?? ALL} onValueChange={(v) => set({ permission: v === ALL ? undefined : v })}>
          <SelectTrigger className="w-60" aria-label="Permission"><SelectValue /></SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>All permissions</SelectItem>
            {(catalogue.data ?? []).flatMap((g) => g.permissions).map((p) => (
              <SelectItem key={p.name} value={p.name}>{p.displayName}</SelectItem>
            ))}
          </SelectContent>
        </Select>
        <DatePicker value={filter.dateFrom ?? null} onChange={(v) => set({ dateFrom: v ?? undefined })} placeholder="From" clearable className="w-40" />
        <DatePicker value={filter.dateTo ?? null} onChange={(v) => set({ dateTo: v ?? undefined })} placeholder="To" clearable className="w-40" />
      </div>
      <DataTable columns={permissionAuditColumns} data={audit.data ?? []} isLoading={audit.isPending} />
    </div>
  );
}
