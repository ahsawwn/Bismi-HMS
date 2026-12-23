import { useState } from "react";
import { FlaskConical } from "lucide-react";
import { toast } from "sonner";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { LabOrderDialog } from "./LabOrderDialog";
import { LabQueueBoard } from "./LabQueueBoard";
import { getLabOrder } from "../api/labApi";
import { useLabOrders } from "../hooks/useLabs";
import type { LabOrder } from "../schemas/labSchema";

export function LabOrdersPanel({
  orders,
}: {
  orders: ReturnType<typeof useLabOrders>;
}) {
  const [selectedOrder, setSelectedOrder] = useState<LabOrder | null>(null);
  const [orderOpen, setOrderOpen] = useState(false);
  const role = useAuthStatus().data?.currentUser?.role;
  const canShare = role === "admin" || role === "lab" || role === "reception";

  async function openOrder(id: number) {
    try {
      setSelectedOrder(await getLabOrder(id));
      setOrderOpen(true);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not load order");
    }
  }

  if (orders.isError) {
    return <EmptyState icon={FlaskConical} title="Could not load lab orders" description={orders.error.message} />;
  }
  if (!orders.isPending && orders.data?.length === 0) {
    return (
      <EmptyState
        icon={FlaskConical}
        title="No lab orders"
        description="Place an order from a visit to see it here."
      />
    );
  }

  return (
    <>
      <LabQueueBoard
        orders={orders.data ?? []}
        isLoading={orders.isPending}
        canShare={canShare}
        onOpen={(id) => void openOrder(id)}
      />
      {selectedOrder && (
        <LabOrderDialog
          order={selectedOrder}
          open={orderOpen}
          onOpenChange={(next) => {
            setOrderOpen(next);
            if (!next) setSelectedOrder(null);
          }}
        />
      )}
    </>
  );
}
