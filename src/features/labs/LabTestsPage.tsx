import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { LabTestDialog } from "./components/LabTestDialog";
import { LabTestsPanel } from "./components/LabTestsPanel";
import { useLabTests } from "./hooks/useLabs";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function LabTestsPage() {
  const tests = useLabTests();
  const auth = useAuthStatus();
  const { canViewBilling } = usePermissions();
  const canManage = auth.data?.currentUser?.role === "admin" || auth.data?.currentUser?.role === "lab";

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Test catalog"
        description="Add tests, set reference ranges, and update results or pricing in one place."
        action={canManage ? <LabTestDialog /> : undefined}
      />
      <LabTestsPanel
        tests={tests}
        canManage={canManage}
        canViewBilling={canViewBilling}
        showAddButton={false}
      />
    </PageContainer>
  );
}
