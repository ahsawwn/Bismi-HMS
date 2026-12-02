import { useState } from "react";
import { Pill } from "lucide-react";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { NightScheduleBanner } from "@/features/pharmacy/night/components/NightScheduleBanner";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card, CardContent } from "@/shared/components/ui/card";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/shared/components/ui/tabs";
import { PharmacyItemDialog } from "./components/PharmacyItemDialog";
import { StockMovementDialog } from "./components/StockMovementDialog";
import {
  pharmacyItemColumns,
  pharmacyMovementColumns,
} from "./components/pharmacy-columns";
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
      />
      <NightScheduleBanner />
      <div className="grid gap-4 sm:grid-cols-3">
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Items</p>
            <p className="text-2xl font-semibold tabular-nums">{items.data?.length ?? 0}</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Low stock</p>
            <p className="text-2xl font-semibold tabular-nums text-destructive">
              {lowStock.data ?? 0}
            </p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Recent movements</p>
            <p className="text-2xl font-semibold tabular-nums">{movements.data?.length ?? 0}</p>
          </CardContent>
        </Card>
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
            <>
              <div className="flex justify-end gap-2">
                <StockMovementDialog items={items.data ?? []} />
                {canManage && <PharmacyItemDialog />}
              </div>
              <DataTable
                columns={pharmacyItemColumns(canManage, setEditingItem)}
                data={items.data ?? []}
                isLoading={items.isPending}
                searchKey="name"
                searchPlaceholder="Search items…"
              />
            </>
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
