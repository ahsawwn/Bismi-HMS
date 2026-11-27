import { useState } from "react";
import { FlaskConical } from "lucide-react";
import { toast } from "sonner";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card, CardContent } from "@/shared/components/ui/card";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/shared/components/ui/tabs";
import { LabOrderDialog } from "./components/LabOrderDialog";
import { LabTestDialog } from "./components/LabTestDialog";
import { labOrderColumns, labTestColumns } from "./components/lab-columns";
import { useLabOrders, useLabTests } from "./hooks/useLabs";
import type { LabOrder, LabTest } from "./schemas/labSchema";

export default function LabsPage() {
  const tests = useLabTests();
  const orders = useLabOrders();
  const auth = useAuthStatus();
  const { canViewBilling } = usePermissions();
  const [editingTest, setEditingTest] = useState<LabTest | null>(null);
  const [selectedOrder, setSelectedOrder] = useState<LabOrder | null>(null);
  const [orderOpen, setOrderOpen] = useState(false);
  const canManage = auth.data?.currentUser?.role === "admin" || auth.data?.currentUser?.role === "lab";

  const activeOrders = (orders.data ?? []).filter(
    (order) => order.status === "ordered" || order.status === "in_progress"
  );

  async function openOrder(id: number) {
    const { getLabOrder } = await import("./api/labApi");
    try {
      setSelectedOrder(await getLabOrder(id));
      setOrderOpen(true);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not load order");
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Labs"
        description={
          canViewBilling
            ? "Test catalog, orders and results. Orders create unpaid charges on the linked visit."
            : "Test catalog, orders and results."
        }
      />
      <div className="grid gap-4 sm:grid-cols-3">
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Active tests</p>
            <p className="text-2xl font-semibold tabular-nums">
              {(tests.data ?? []).filter((test) => test.active).length}
            </p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Pending orders</p>
            <p className="text-2xl font-semibold tabular-nums">{activeOrders.length}</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Total orders</p>
            <p className="text-2xl font-semibold tabular-nums">{orders.data?.length ?? 0}</p>
          </CardContent>
        </Card>
      </div>

      <Tabs defaultValue="orders">
        <TabsList>
          <TabsTrigger value="orders">Orders</TabsTrigger>
          <TabsTrigger value="tests">Test catalog</TabsTrigger>
        </TabsList>
        <TabsContent value="orders" className="space-y-4">
          {!orders.isPending && orders.data?.length === 0 ? (
            <EmptyState
              icon={FlaskConical}
              title="No lab orders"
              description="Place an order from a visit to see it here."
            />
          ) : (
            <DataTable
              columns={labOrderColumns((id) => void openOrder(id))}
              data={orders.data ?? []}
              isLoading={orders.isPending}
              searchKey="patientName"
              searchPlaceholder="Search orders…"
            />
          )}
        </TabsContent>
        <TabsContent value="tests" className="space-y-4">
          {!tests.isPending && tests.data?.length === 0 ? (
            <EmptyState
              icon={FlaskConical}
              title="No lab tests yet"
              description={canManage ? "Add tests to the catalog to start ordering." : "Ask a manager to add tests."}
              action={canManage ? <LabTestDialog /> : undefined}
            />
          ) : (
            <>
              {canManage && (
                <div className="flex justify-end">
                  <LabTestDialog />
                </div>
              )}
              <DataTable
                columns={labTestColumns(canManage, setEditingTest, canViewBilling)}
                data={tests.data ?? []}
                isLoading={tests.isPending}
                searchKey="name"
                searchPlaceholder="Search tests…"
              />
            </>
          )}
        </TabsContent>
      </Tabs>

      {editingTest && (
        <LabTestDialog
          key={editingTest.id}
          test={editingTest}
          open={Boolean(editingTest)}
          onOpenChange={(next) => {
            if (!next) setEditingTest(null);
          }}
        />
      )}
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
    </div>
  );
}
