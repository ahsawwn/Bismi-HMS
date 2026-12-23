import { useState } from "react";
import { AlertTriangle, ArrowLeftRight, Pill } from "lucide-react";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { NightScheduleBanner } from "@/features/pharmacy/night/components/NightScheduleBanner";
import { StatCard } from "@/shared/components/layout/StatCard";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/shared/components/ui/tabs";
import { PharmacyItemGrid } from "./components/PharmacyItemGrid";
import { PharmacyItemDialog } from "./components/PharmacyItemDialog";
import { StockMovementDialog } from "./components/StockMovementDialog";
import { pharmacyMovementColumns } from "./components/pharmacy-columns";
import {
  usePharmacyItems,
  usePharmacyLowStock,
  usePharmacyMovements,
} from "./hooks/usePharmacy";
import type { PharmacyItem } from "./schemas/pharmacySchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function PharmacyPage() {
  const items = usePharmacyItems();
  const movements = usePharmacyMovements();
  const lowStock = usePharmacyLowStock();
  const auth = useAuthStatus();
  const [editingItem, setEditingItem] = useState<PharmacyItem | null>(null);
  const canManage =
    auth.data?.currentUser?.role === "admin" || auth.data?.currentUser?.role === "pharmacy";

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Pharmacy"
        description="Stock, purchases and sales. Purchases post expenses and sales post income."
        action={
          <div className="flex flex-wrap gap-2">
            <StockMovementDialog items={items.data ?? []} />
            {canManage && <PharmacyItemDialog />}
          </div>
        }
      />
      <NightScheduleBanner />
      <div className="grid gap-4 sm:grid-cols-3">
        <StatCard icon={Pill} label="Items" value={items.data?.length ?? 0} loading={items.isPending} />
        <StatCard
          icon={AlertTriangle}
          label="Low stock"
          value={lowStock.data ?? 0}
          valueClassName={lowStock.data ? "text-destructive" : undefined}
          loading={lowStock.isPending}
        />
        <StatCard icon={ArrowLeftRight} label="Recent movements" value={movements.data?.length ?? 0} loading={movements.isPending} />
      </div>

      <Tabs defaultValue="items">
        <TabsList>
          <TabsTrigger value="items">Items</TabsTrigger>
          <TabsTrigger value="movements">Movements</TabsTrigger>
        </TabsList>
        <TabsContent value="items" className="space-y-4">
          {!items.isPending && items.data?.length === 0 ? (
            <EmptyState
              icon={Pill}
              title="No pharmacy items"
              description={canManage ? "Add your first item to track stock." : "Ask a manager to add items."}
              action={canManage ? <PharmacyItemDialog /> : undefined}
            />
          ) : (
            <PharmacyItemGrid
              items={items.data ?? []}
              isLoading={items.isPending}
              onEdit={canManage ? setEditingItem : undefined}
            />
          )}
        </TabsContent>
        <TabsContent value="movements" className="space-y-4">
          {!movements.isPending && movements.data?.length === 0 ? (
            <EmptyState
              icon={Pill}
              title="No movements yet"
              description="Record a purchase or sale to see stock history here."
            />
          ) : (
            <DataTable
              columns={pharmacyMovementColumns}
              data={movements.data ?? []}
              isLoading={movements.isPending}
              searchKey="itemName"
              searchPlaceholder="Search movements…"
            />
          )}
        </TabsContent>
      </Tabs>

      {editingItem && (
        <PharmacyItemDialog
          key={editingItem.id}
          item={editingItem}
          open={Boolean(editingItem)}
          onOpenChange={(next) => {
            if (!next) setEditingItem(null);
          }}
        />
      )}
    </PageContainer>
  );
}
