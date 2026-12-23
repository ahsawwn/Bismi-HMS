import { useState } from "react";
import { Plus, Siren } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { CriticalStockPanel } from "./components/CriticalStockPanel";
import { RestockDialog } from "./components/RestockDialog";
import { TrolleyActivityFeed } from "./components/TrolleyActivityFeed";
import { TrolleyBatchesSheet } from "./components/TrolleyBatchesSheet";
import { TrolleyItemDialog } from "./components/TrolleyItemDialog";
import { TrolleyStatCards } from "./components/TrolleyStatCards";
import { trolleyColumns } from "./components/trolley-columns";
import { useTrolleyItems, useTrolleyStatus } from "./hooks/useTrolley";
import type { TrolleyItem } from "./schemas/trolleySchema";

const STATUS_FILTER = {
  columnId: "status",
  title: "Status",
  options: [
    { value: "ok", label: "OK" },
    { value: "low", label: "Low" },
    { value: "critical", label: "Critical" },
    { value: "inactive", label: "Off list" },
  ],
};

export default function TrolleyPage() {
  const items = useTrolleyItems();
  const status = useTrolleyStatus();
  const [batchesOf, setBatchesOf] = useState<number | null>(null);
  const [restocking, setRestocking] = useState<TrolleyItem | null>(null);
  const [editing, setEditing] = useState<TrolleyItem | null>(null);
  const [creating, setCreating] = useState(false);
  const columns = trolleyColumns({
    onBatches: (item) => setBatchesOf(item.id),
    onRestock: setRestocking,
    onEdit: setEditing,
  });

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Emergency trolley"
        description="Crash-cart stock by batch. Restock from the main pharmacy; use the earliest expiry first."
        action={<Button size="sm" onClick={() => setCreating(true)}><Plus /> Add item</Button>}
      />
      <TrolleyStatCards status={status.data} />
      <CriticalStockPanel items={items.data ?? []} onRestock={setRestocking} />
      {!items.isPending && items.data?.length === 0 ? (
        <EmptyState
          icon={Siren}
          title="No trolley items yet"
          description="Add the drugs kept on the trolley, or ask an admin to seed the common list in Settings → Pharmacy."
          action={<Button size="sm" onClick={() => setCreating(true)}><Plus /> Add item</Button>}
        />
      ) : (
        <>
          <DataTable
            columns={columns}
            data={items.data ?? []}
            isLoading={items.isPending}
            searchKey="name"
            searchPlaceholder="Search trolley items…"
            facetedFilters={[STATUS_FILTER]}
          />
        </>
      )}
      {items.isError && <p className="text-sm text-destructive">{items.error.message}</p>}
      <TrolleyActivityFeed />

      {batchesOf !== null && <TrolleyBatchesSheet itemId={batchesOf} onClose={() => setBatchesOf(null)} />}
      {restocking && <RestockDialog item={restocking} onClose={() => setRestocking(null)} />}
      <TrolleyItemDialog
        key={editing?.id ?? "new"}
        item={editing ?? undefined}
        open={creating || editing !== null}
        onOpenChange={(open) => {
          if (open) return;
          setCreating(false);
          setEditing(null);
        }}
      />
    </PageContainer>
  );
}
