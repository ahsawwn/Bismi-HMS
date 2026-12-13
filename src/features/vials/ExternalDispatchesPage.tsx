import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { AwaitingTubesCard } from "./components/AwaitingTubesCard";
import { DispatchList } from "./components/DispatchList";

/** `/labs/dispatches`: referral tubes going to the external lab (lab and desk). */
export default function ExternalDispatchesPage() {
  const { canCollect } = usePermissions();
  return (
    <PageContainer max="wide">
      <PageHeader
        title="External lab"
        description="Send referral tubes out, mark them received, and record the external lab's bill."
      />
      <div className="grid gap-6 lg:grid-cols-2">
        <AwaitingTubesCard />
        <DispatchList canPay={canCollect} />
      </div>
    </PageContainer>
  );
}
