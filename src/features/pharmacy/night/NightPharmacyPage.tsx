import { useState } from "react";
import { Link } from "react-router-dom";
import { History, Moon, Pill } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { CycleStatusCard } from "./components/CycleStatusCard";
import { DispenseDialog } from "./components/DispenseDialog";
import { DisposeBatchDialog } from "./components/DisposeBatchDialog";
import { NightBatchList, nightStockColumns } from "./components/night-stock-columns";
import { useNightStock } from "./hooks/useNight";
import type { NightBatch } from "./schemas/nightSchema";

export default function NightPharmacyPage() {
  const stock = useNightStock();
  const [dispensing, setDispensing] = useState<number | null | undefined>(undefined);
  const [disposing, setDisposing] = useState<NightBatch | null>(null);
  const cycleOpen = stock.data?.cycleId != null;
  const items = stock.data?.items ?? [];
  const batches = stock.data?.batches ?? [];
  const columns = nightStockColumns((item) => setDispensing(item.id), cycleOpen);

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Night pharmacy"
        description="23:00–08:00 stock moved from the main pharmacy each night and returned each morning, by batch."
        action={
          <div className="flex flex-wrap gap-2">
            <Button asChild variant="outline" size="sm">
              <Link to="/pharmacy/night/cycles"><History /> Cycle history</Link>
            </Button>
            {cycleOpen && items.length > 0 && <Button size="sm" onClick={() => setDispensing(null)}>Dispense</Button>}
          </div>
        }
      />
      <CycleStatusCard />
      {!stock.isPending && items.length === 0 ? (
        <EmptyState
          icon={Pill}
          title="No night items yet"
          description="Choose which main-pharmacy items are kept at night in Settings → Night Pharmacy."
        />
      ) : !cycleOpen && !stock.isPending ? (
        <EmptyState
          icon={Moon}
          title="No night stock right now"
          description="Stock arrives from the main pharmacy when the night cycle opens, and goes back when it closes."
        />
      ) : (
        <>
          <DataTable
            columns={columns}
            data={items}
            isLoading={stock.isPending}
            searchKey="name"
            searchPlaceholder="Search night items…"
            renderExpanded={(item) => (
              <NightBatchList batches={batches.filter((b) => b.nightItemId === item.id)} onDispose={setDisposing} />
            )}
          />
        </>
      )}
      {stock.isError && <p className="text-sm text-destructive">{stock.error.message}</p>}
      {dispensing !== undefined && (
        <DispenseDialog items={items} batches={batches} initialItemId={dispensing} onClose={() => setDispensing(undefined)} />
      )}
      {disposing && <DisposeBatchDialog batch={disposing} onClose={() => setDisposing(null)} />}
    </PageContainer>
  );
}
