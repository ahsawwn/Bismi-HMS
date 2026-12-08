import { useState } from "react";
import { TriangleAlert } from "lucide-react";

import type { RoleProfile } from "@/features/auth/schemas/authSchema";
import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useChangeRoleDefault, usePermissionCatalogue, useRoleDefaultPermissions } from "../hooks/usePermissionAdmin";
import { usePermission } from "../hooks/usePermission";
import { PERMISSION_ROLES } from "../lib/permissionLabels";
import { PermissionMatrix } from "./PermissionMatrix";
import { RoleDefaultConfirmDialog, type PendingRoleChange } from "./RoleDefaultConfirmDialog";

export function RoleDefaultsPane() {
  const [role, setRole] = useState<RoleProfile>("reception");
  const [pending, setPending] = useState<PendingRoleChange | null>(null);
  const catalogue = usePermissionCatalogue();
  const defaults = useRoleDefaultPermissions();
  const change = useChangeRoleDefault();
  const canManage = usePermission("manage_permissions").allowed;
  const held = new Set(defaults.data?.find((entry) => entry.role === role)?.permissions ?? []);
  const isAdmin = role === "admin";

  return (
    <div className="grid gap-4 md:grid-cols-[12rem_1fr]">
      <nav aria-label="Roles" className="flex gap-1 overflow-x-auto md:flex-col">
        {PERMISSION_ROLES.map((entry) => (
          <button
            key={entry.role}
            type="button"
            onClick={() => setRole(entry.role)}
            aria-current={entry.role === role ? "page" : undefined}
            className={cn(
              "rounded-md px-3 py-2 text-left text-sm whitespace-nowrap hover:bg-accent",
              entry.role === role && "bg-accent font-medium",
            )}
          >
            {entry.label}
          </button>
        ))}
      </nav>
      <div className="space-y-4">
        <Alert>
          <TriangleAlert />
          <AlertTitle>Role defaults affect every user with this role</AlertTitle>
          <AlertDescription>
            {isAdmin
              ? "Administrators always hold every permission; this cannot be changed."
              : "Use user-level overrides for individual exceptions."}
          </AlertDescription>
        </Alert>
        {catalogue.isPending || defaults.isPending ? (
          <Skeleton className="h-64" />
        ) : (
          <PermissionMatrix
            categories={catalogue.data ?? []}
            isChecked={(name) => isAdmin || held.has(name)}
            disabled={isAdmin || !canManage || change.isPending}
            onToggle={(permission, checked) =>
              setPending({ role, permissionName: permission.name, displayName: permission.displayName, revoke: !checked })
            }
          />
        )}
      </div>
      <RoleDefaultConfirmDialog
        change={pending}
        pending={change.isPending}
        onClose={() => setPending(null)}
        onConfirm={(next) =>
          change.mutate(
            { role: next.role as RoleProfile, permissionName: next.permissionName, revoke: next.revoke },
            { onSettled: () => setPending(null) },
          )
        }
      />
    </div>
  );
}
