import { useNavigate, useParams } from "react-router-dom";

import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { BloodDisabledNotice } from "./components/BloodDisabledNotice";
import { DashboardTab } from "./components/DashboardTab";
import { InventoryTab } from "./components/InventoryTab";
import { RequestsTab } from "./components/RequestsTab";
import { TransfusionsTab } from "./components/TransfusionsTab";

const TABS = ["dashboard", "requests", "inventory", "transfusions", "reactions"];

/** Units come from external banks (Aga Khan, Indus, Hussaini…); Bismi does not collect blood. */
export default function BloodBankPage() {
  const navigate = useNavigate();
  const { tab: param } = useParams();
  const tab = param && TABS.includes(param) ? param : "dashboard";
  const setTab = (next: string) =>
    void navigate(next === "dashboard" ? "/blood-bank" : `/blood-bank/${next}`, { replace: true });

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Blood bank"
        description="Units received from external blood banks, cross-match requests, issue and transfusion records."
      />
      <BloodDisabledNotice />
      <Tabs value={tab} onValueChange={setTab}>
        <TabsList className="flex h-auto flex-wrap gap-1">
          <TabsTrigger value="dashboard">Dashboard</TabsTrigger>
          <TabsTrigger value="requests">Requests</TabsTrigger>
          <TabsTrigger value="inventory">Inventory</TabsTrigger>
          <TabsTrigger value="transfusions">Transfusions</TabsTrigger>
          <TabsTrigger value="reactions">Reaction log</TabsTrigger>
        </TabsList>
        <TabsContent value="dashboard"><DashboardTab onOpenTab={setTab} /></TabsContent>
        <TabsContent value="requests"><RequestsTab /></TabsContent>
        <TabsContent value="inventory"><InventoryTab /></TabsContent>
        <TabsContent value="transfusions"><TransfusionsTab /></TabsContent>
        <TabsContent value="reactions"><TransfusionsTab reactionsOnly /></TabsContent>
      </Tabs>
    </PageContainer>
  );
}
