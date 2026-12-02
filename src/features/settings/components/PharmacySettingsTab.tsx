import { useState } from "react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { PharmacyItemDialog } from "@/features/pharmacy/components/PharmacyItemDialog";
import { pharmacyItemColumns } from "@/features/pharmacy/components/pharmacy-columns";
import { usePharmacyItems } from "@/features/pharmacy/hooks/usePharmacy";
import type { PharmacyItem } from "@/features/pharmacy/schemas/pharmacySchema";
import { TrolleySettingsCard } from "./TrolleySettingsCard";

/** Main pharmacy catalog and the emergency trolley settings. Night stock defaults live in NightPharmacySettingsTab. */
export function PharmacySettingsTab() {
  const items = usePharmacyItems();
  const [editingItem, setEditingItem] = useState<PharmacyItem | null>(null);

  return (
    <div className="space-y-4">
      <TrolleySettingsCard />
      <div className="flex justify-end"><PharmacyItemDialog /></div>
      <DataTable
        columns={pharmacyItemColumns(true, setEditingItem)}
        data={items.data ?? []}
        isLoading={items.isPending}
        searchKey="name"
        searchPlaceholder="Search items…"
      />
      {editingItem && (
        <PharmacyItemDialog
          key={editingItem.id}
          item={editingItem}
          open
          onOpenChange={(next) => { if (!next) setEditingItem(null); }}
        />
      )}
    </div>
  );
}
