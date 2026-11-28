import { useState } from "react";
import { Layers3, Pencil } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { LabProfileDialog } from "./LabProfileDialog";
import { labProfileColumns } from "./lab-columns";
import { useLabProfiles } from "../hooks/useLabs";
import type { LabProfile } from "../schemas/labSchema";

export function LabProfilesPanel({
  profiles,
  canManage,
  canViewBilling,
  showAddButton = true,
}: {
  profiles: ReturnType<typeof useLabProfiles>;
  canManage: boolean;
  canViewBilling: boolean;
  showAddButton?: boolean;
}) {
  const [editingProfile, setEditingProfile] = useState<LabProfile | null>(null);

  if (!profiles.isPending && profiles.data?.length === 0) {
    return (
      <EmptyState
        icon={Layers3}
        title="No lab profiles yet"
        description={canManage ? "Group tests into reusable panels." : "Ask a manager to add profiles."}
        action={canManage ? <LabProfileDialog /> : undefined}
      />
    );
  }

  return (
    <>
      {canManage && showAddButton && (
        <div className="flex justify-end">
          <LabProfileDialog />
        </div>
      )}
      <DataTable
        columns={labProfileColumns(canManage, setEditingProfile, canViewBilling)}
        data={profiles.data ?? []}
        isLoading={profiles.isPending}
        searchKey="name"
        searchPlaceholder="Search profiles…"
        rowActionsLabel="Profile actions"
        rowActions={(profile) =>
          canManage
            ? [{
                label: "Edit profile",
                icon: <Pencil />,
                onSelect: () => setEditingProfile(profile),
              }]
            : []
        }
      />
      {editingProfile && (
        <LabProfileDialog
          key={editingProfile.id}
          profile={editingProfile}
          open
          onOpenChange={(next) => { if (!next) setEditingProfile(null); }}
        />
      )}
    </>
  );
}
