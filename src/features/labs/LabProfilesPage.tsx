import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { LabProfileDialog } from "./components/LabProfileDialog";
import { LabProfilesPanel } from "./components/LabProfilesPanel";
import { useLabProfiles } from "./hooks/useLabs";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function LabProfilesPage() {
  const profiles = useLabProfiles();
  const auth = useAuthStatus();
  const { canViewBilling } = usePermissions();
  const canManage = auth.data?.currentUser?.role === "admin" || auth.data?.currentUser?.role === "lab";

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Test profiles"
        description="Group frequently ordered tests into reusable panels and keep them up to date."
        action={canManage ? <LabProfileDialog /> : undefined}
      />
      <LabProfilesPanel
        profiles={profiles}
        canManage={canManage}
        canViewBilling={canViewBilling}
        showAddButton={false}
      />
    </PageContainer>
  );
}
