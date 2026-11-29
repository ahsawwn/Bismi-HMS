import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { LabProfileDialog } from "@/features/labs/components/LabProfileDialog";
import { LabProfilesPanel } from "@/features/labs/components/LabProfilesPanel";
import { useLabProfiles } from "@/features/labs/hooks/useLabs";

/** Settings is admin-only, so the admin can always manage profiles here. */
export function LabProfilesSettingsTab() {
  const profiles = useLabProfiles();
  const { canViewBilling } = usePermissions();

  return (
    <div className="space-y-4">
      <div className="flex justify-end"><LabProfileDialog /></div>
      <LabProfilesPanel
        profiles={profiles}
        canManage
        canViewBilling={canViewBilling}
        showAddButton={false}
      />
    </div>
  );
}
