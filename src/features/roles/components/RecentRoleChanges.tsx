import { useState } from "react";
import { ChevronDown, ChevronRight, Undo2 } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useRoleCapabilityChanges, useUndoRoleCapabilityChange } from "../hooks/useRoles";
import type { RoleCapabilityChange } from "../schemas/roleSchema";

function describe(change: RoleCapabilityChange): string {
  const verb = change.eventType === "role.capability.added" ? "Added" : "Removed";
  const preposition = change.eventType === "role.capability.added" ? "to" : "from";
  return `${verb} "${change.capabilityLabel}" ${preposition} "${change.roleLabel}"`;
}

export function RecentRoleChanges() {
  const [open, setOpen] = useState(false);
  const changes = useRoleCapabilityChanges();
  const undo = useUndoRoleCapabilityChange();

  return (
    <div className="border-t pt-3">
      <button
        type="button"
        className="flex items-center gap-1.5 text-sm font-medium text-muted-foreground hover:text-foreground"
        onClick={() => setOpen((value) => !value)}
      >
        {open ? <ChevronDown className="size-4" /> : <ChevronRight className="size-4" />}
        Recent changes
      </button>
      {open && (
        <div className="mt-3 space-y-2">
          {changes.isPending ? (
            <Skeleton className="h-24 w-full" />
          ) : !changes.data?.length ? (
            <p className="text-sm text-muted-foreground">No capability changes yet.</p>
          ) : (
            changes.data.map((change, index) => (
              <div
                key={change.id}
                className="flex items-center justify-between gap-3 rounded-md border px-3 py-2 text-sm"
              >
                <div>
                  <p>{describe(change)}</p>
                  <p className="text-xs text-muted-foreground">
                    {change.createdAt} · {change.actor ?? "unknown"} · affects {change.affectedUserCount}{" "}
                    user{change.affectedUserCount === 1 ? "" : "s"}
                    {change.wasCritical && " · critical"}
                  </p>
                </div>
                {index === 0 && (
                  <Button
                    size="sm"
                    variant="outline"
                    loading={undo.isPending}
                    onClick={() =>
                      undo.mutate(undefined, {
                        onSuccess: () => toast.success("Change undone"),
                        onError: (error) => toast.error(error.message),
                      })
                    }
                  >
                    <Undo2 /> Undo
                  </Button>
                )}
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
