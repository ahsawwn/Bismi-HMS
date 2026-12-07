import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { LabTestDialog } from "./components/LabTestDialog";
import { LabTestsCatalog } from "./components/catalog/LabTestsCatalog";
import { SeedTestsButton } from "./components/catalog/SeedTestsButton";

export default function LabTestsPage() {
  const auth = useAuthStatus();
  const { canViewBilling } = usePermissions();
  const role = auth.data?.currentUser?.role;
  const isAdmin = role === "admin";
  const canManage = isAdmin || role === "lab";
  const actions = canManage ? (
    <div className="flex flex-wrap gap-2">
      {isAdmin && <SeedTestsButton />}
      <LabTestDialog />
    </div>
  ) : undefined;

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Test catalog"
        description="Tests, reference ranges, formulas and prices — pick a test to see and edit it."
        action={actions}
      />
      <LabTestsCatalog canManage={canManage} isAdmin={isAdmin} showPrice={canViewBilling} emptyAction={actions} />
    </PageContainer>
  );
}
