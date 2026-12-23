import { PageHeader } from "@/shared/components/layout/PageHeader";
import { LabOrdersPanel } from "./components/LabOrdersPanel";
import { LabsSummaryCards } from "./components/LabsSummaryCards";
import { useLabOrders } from "./hooks/useLabs";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function LabsPage() {
  const orders = useLabOrders();

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Lab queue"
        description="Orders and results. Test catalog and profiles have their own pages."
      />
      <LabsSummaryCards orders={orders.data ?? []} loading={orders.isPending} />
      <LabOrdersPanel orders={orders} />
    </PageContainer>
  );
}
