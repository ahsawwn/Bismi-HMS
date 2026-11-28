import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { LabOrdersPanel } from "./components/LabOrdersPanel";
import { LabProfilesPanel } from "./components/LabProfilesPanel";
import { LabsSummaryCards } from "./components/LabsSummaryCards";
import { LabTestsPanel } from "./components/LabTestsPanel";
import { useLabOrders, useLabProfiles, useLabTests } from "./hooks/useLabs";

export default function LabsPage() {
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const orders = useLabOrders();
  const auth = useAuthStatus();
  const { canViewBilling } = usePermissions();
  const canManage = auth.data?.currentUser?.role === "admin" || auth.data?.currentUser?.role === "lab";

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
      <LabsSummaryCards
        tests={tests.data ?? []}
        profiles={profiles.data ?? []}
        orders={orders.data ?? []}
      />

      <Tabs defaultValue="orders">
        <TabsList>
          <TabsTrigger value="orders">Orders</TabsTrigger>
          <TabsTrigger value="profiles">Test profiles</TabsTrigger>
          <TabsTrigger value="tests">Test catalog</TabsTrigger>
        </TabsList>
        <TabsContent value="orders" className="space-y-4">
          <LabOrdersPanel orders={orders} />
        </TabsContent>
        <TabsContent value="profiles" className="space-y-4">
          <LabProfilesPanel
            profiles={profiles}
            canManage={canManage}
            canViewBilling={canViewBilling}
          />
        </TabsContent>
        <TabsContent value="tests" className="space-y-4">
          <LabTestsPanel
            tests={tests}
            canManage={canManage}
            canViewBilling={canViewBilling}
          />
        </TabsContent>
      </Tabs>
    </div>
  );
}
