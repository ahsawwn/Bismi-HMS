import { useState } from "react";
import { PackageOpen } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/shared/components/ui/sheet";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { useTrolleyItem, useTrolleyStatus } from "../hooks/useTrolley";
import { EXPIRY_BADGE, expiryLevel, formatQty } from "../lib/trolley-status";
import type { TrolleyBatch } from "../schemas/trolleySchema";
import { ConsumeDialog } from "./ConsumeDialog";
import { DisposeExpiredDialog } from "./DisposeExpiredDialog";

/** Per-batch view of one trolley item, oldest expiry first (use these first). */
export function TrolleyBatchesSheet({ itemId, onClose }: { itemId: number; onClose: () => void }) {
  const detail = useTrolleyItem(itemId);
  const status = useTrolleyStatus();
  const [consuming, setConsuming] = useState<TrolleyBatch | null>(null);
  const [disposing, setDisposing] = useState<TrolleyBatch | null>(null);
  const item = detail.data?.item;
  const warning = status.data?.warningDays ?? 90;
  const critical = status.data?.criticalDays ?? 30;

  return (
    <Sheet open onOpenChange={(open) => !open && onClose()}>
      <SheetContent side="right" className="w-full overflow-y-auto sm:max-w-lg">
        <SheetHeader>
          <SheetTitle>{item?.name ?? "Batches"}</SheetTitle>
          <SheetDescription>
            {item ? `${formatQty(item.usableQty, item.unit)} usable · use the top batch first` : "Loading…"}
          </SheetDescription>
        </SheetHeader>
        <div className="space-y-3 px-4 pb-4">
          {detail.isPending ? (
            <Skeleton className="h-32 w-full" />
          ) : detail.isError ? (
            <p className="text-sm text-destructive">{detail.error.message}</p>
          ) : detail.data.batches.length === 0 ? (
            <EmptyState icon={PackageOpen} title="No stock on the trolley" description="Restock this item from the main pharmacy." />
          ) : (
            detail.data.batches.map((batch) => {
              const badge = EXPIRY_BADGE[expiryLevel(batch, warning, critical)];
              return (
                <div key={batch.id} className="space-y-2 rounded-lg border bg-card p-3">
                  <div className="flex items-start justify-between gap-2">
                    <div>
                      <p className="font-medium">Batch {batch.batchNo}</p>
                      <p className="tabular text-sm text-muted-foreground">
                        Expires {formatDisplayDate(batch.expiryOn)}
                        {batch.expired ? "" : ` · ${batch.daysToExpiry} days left`}
                      </p>
                    </div>
                    <div className="text-right">
                      <p className="tabular text-lg font-semibold">{batch.qty}</p>
                      <StatusBadge status={badge.status} label={badge.label} />
                    </div>
                  </div>
                  <p className="text-xs text-muted-foreground">
                    From {batch.sourcePharmacyItemName ?? "unknown"}
                    {batch.sourcePharmacyBatchNo ? ` (pharmacy batch ${batch.sourcePharmacyBatchNo})` : ""} · restocked{" "}
                    {batch.restockedAt}
                  </p>
                  <div className="flex justify-end gap-2">
                    {batch.expired ? (
                      <Button size="sm" variant="destructive" onClick={() => setDisposing(batch)}>Dispose</Button>
                    ) : (
                      <Button size="sm" onClick={() => setConsuming(batch)}>Consume</Button>
                    )}
                  </div>
                </div>
              );
            })
          )}
        </div>
      </SheetContent>
      {consuming && item && (
        <ConsumeDialog batch={consuming} unit={item.unit} onClose={() => setConsuming(null)}
          onDispose={() => { setDisposing(consuming); setConsuming(null); }} />
      )}
      {disposing && item && (
        <DisposeExpiredDialog batch={disposing} unit={item.unit} onClose={() => setDisposing(null)} />
      )}
    </Sheet>
  );
}
