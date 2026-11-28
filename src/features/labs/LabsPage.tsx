import { PageHeader } from "@/shared/components/layout/PageHeader";
import { LabOrdersPanel } from "./components/LabOrdersPanel";
import { LabsSummaryCards } from "./components/LabsSummaryCards";
import { useLabOrders } from "./hooks/useLabs";

export default function LabsPage() {
  const orders = useLabOrders();

  return (
    <div className="space-y-6">
      <PageHeader
        title="Lab queue"
        description="Orders and results. Test catalog and profiles have their own pages."
      />
      <LabsSummaryCards orders={orders.data ?? []} />
      <LabOrdersPanel orders={orders} />
    </div>
  );
}
