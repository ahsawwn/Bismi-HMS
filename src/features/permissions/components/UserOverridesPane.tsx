import { useState } from "react";
import { UserRound, X } from "lucide-react";

import { useUsers } from "@/features/users/hooks/useUsers";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { usePermissionCatalogue, useRevokeUserGrant, useUserPermissions } from "../hooks/usePermissionAdmin";
import { roleLabel } from "../lib/permissionLabels";
import { GrantPermissionDialog } from "./GrantPermissionDialog";
import { RequirePermission } from "./RequirePermission";

export function UserOverridesPane() {
  const users = useUsers();
  const [userId, setUserId] = useState<number | null>(null);
  const [granting, setGranting] = useState(false);
  const detail = useUserPermissions(userId);
  const catalogue = usePermissionCatalogue();
  const revoke = useRevokeUserGrant();
  const names = new Map(catalogue.data?.flatMap((g) => g.permissions).map((p) => [p.name, p.displayName]));
  const user = users.data?.find((entry) => entry.id === userId);
  const data = detail.data;

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end gap-3">
        <div className="grid min-w-64 gap-1.5">
          <label className="text-sm font-medium" htmlFor="override-user">User</label>
          <Select value={userId ? String(userId) : ""} onValueChange={(value) => setUserId(Number(value))}>
            <SelectTrigger id="override-user"><SelectValue placeholder="Select a user" /></SelectTrigger>
            <SelectContent>
              {(users.data ?? []).map((entry) => (
                <SelectItem key={entry.id} value={String(entry.id)}>
                  {entry.fullName} · {entry.roleLabel}{entry.active ? "" : " (inactive)"}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        {data && !data.isAdmin && (
          <RequirePermission permission="manage_permissions" action="manage permissions">
            <Button onClick={() => setGranting(true)}>Grant new permission</Button>
          </RequirePermission>
        )}
      </div>

      {!userId && <EmptyState icon={UserRound} title="Choose a user" description="See what their role gives them and add exceptions." />}
      {userId && detail.isPending && <Skeleton className="h-40" />}
      {data && data.isAdmin && (
        <p className="text-sm text-muted-foreground">Administrators hold every permission. Overrides are not needed.</p>
      )}
      {data && !data.isAdmin && (
        <div className="grid gap-4 lg:grid-cols-2">
          <section className="space-y-2 rounded-lg border p-3">
            <h3 className="text-sm font-semibold">Additional grants</h3>
            <p className="text-sm text-muted-foreground">
              This user has {data.userGrants.length} additional permission{data.userGrants.length === 1 ? "" : "s"} beyond their role.
            </p>
            <ul className="space-y-2">
              {data.userGrants.map((grant) => (
                <li key={grant.permission} className="flex items-start gap-2 rounded-md bg-muted/40 p-2 text-sm">
                  <div className="flex-1">
                    <p className="font-medium">{grant.displayName}</p>
                    <p className="text-xs text-muted-foreground">
                      By {grant.grantedBy ?? "unknown"} · {grant.grantedAt}{grant.notes ? ` · ${grant.notes}` : ""}
                    </p>
                  </div>
                  <RequirePermission permission="manage_permissions" action="manage permissions">
                    <Button
                      size="sm"
                      variant="outline"
                      disabled={revoke.isPending}
                      onClick={() => revoke.mutate({ userId: data.userId, permissionName: grant.permission })}
                    >
                      <X /> Remove
                    </Button>
                  </RequirePermission>
                </li>
              ))}
            </ul>
          </section>
          <section className="space-y-2 rounded-lg border p-3">
            <h3 className="text-sm font-semibold">Inherited from role ({roleLabel(data.role)})</h3>
            <div className="flex flex-wrap gap-1.5">
              {data.roleDefaults.map((name) => (
                <Badge key={name} variant="secondary">{names.get(name) ?? name}</Badge>
              ))}
            </div>
          </section>
        </div>
      )}
      {granting && data && user && (
        <GrantPermissionDialog
          userId={data.userId}
          userName={user.fullName}
          held={new Set(data.effective)}
          onClose={() => setGranting(false)}
        />
      )}
    </div>
  );
}
