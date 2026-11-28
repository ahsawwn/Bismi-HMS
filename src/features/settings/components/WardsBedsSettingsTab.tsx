import { useState } from "react";
import { BedDouble, Building2 } from "lucide-react";

import { BedDialog } from "@/features/ipd/components/BedDialog";
import { WardDialog } from "@/features/ipd/components/WardDialog";
import { bedColumns, wardColumns } from "@/features/ipd/components/ipd-columns";
import { useBeds, useWards } from "@/features/ipd/hooks/useIpd";
import type { Bed, Ward } from "@/features/ipd/schemas/ipdSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";

export function WardsBedsSettingsTab() {
  const wards = useWards();
  const beds = useBeds();
  const [editingWard, setEditingWard] = useState<Ward | null>(null);
  const [editingBed, setEditingBed] = useState<Bed | null>(null);

  return (
    <Tabs defaultValue="wards" className="space-y-4">
      <TabsList>
        <TabsTrigger value="wards">Wards</TabsTrigger>
        <TabsTrigger value="beds">Beds</TabsTrigger>
      </TabsList>
      <TabsContent value="wards" className="space-y-4">
        <div className="flex justify-end"><WardDialog /></div>
        {!wards.isPending && wards.data?.length === 0 ? (
          <EmptyState icon={Building2} title="No wards yet" description="Create a ward to start assigning beds." />
        ) : (
          <DataTable
            columns={wardColumns(setEditingWard, true)}
            data={wards.data ?? []}
            isLoading={wards.isPending}
            searchKey="name"
            searchPlaceholder="Search wards…"
          />
        )}
      </TabsContent>
      <TabsContent value="beds" className="space-y-4">
        <div className="flex justify-end"><BedDialog wards={wards.data ?? []} /></div>
        {!beds.isPending && beds.data?.length === 0 ? (
          <EmptyState icon={BedDouble} title="No beds yet" description="Add a ward, then add beds to it." />
        ) : (
          <DataTable
            columns={bedColumns(setEditingBed, true, true)}
            data={beds.data ?? []}
            isLoading={beds.isPending}
            searchKey="bedNumber"
            searchPlaceholder="Search beds…"
          />
        )}
      </TabsContent>
      {editingWard && (
        <WardDialog
          key={editingWard.id}
          ward={editingWard}
          open
          onOpenChange={(next) => { if (!next) setEditingWard(null); }}
        />
      )}
      {editingBed && (
        <BedDialog
          key={editingBed.id}
          bed={editingBed}
          wards={wards.data ?? []}
          open
          onOpenChange={(next) => { if (!next) setEditingBed(null); }}
        />
      )}
    </Tabs>
  );
}
