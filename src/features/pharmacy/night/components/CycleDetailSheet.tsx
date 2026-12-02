import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/shared/components/ui/sheet";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { useNightCycle } from "../hooks/useNight";
import { timeOf } from "../lib/night-format";
import { DiscrepancyTable } from "./DiscrepancyTable";

const KIND_LABEL = { restock: "Restock", dispense: "Dispense", return: "Return", discard: "Discard" } as const;

/** Every movement of one cycle, with its per-item reconciliation. */
export function CycleDetailSheet({ cycleId, onClose }: { cycleId: number; onClose: () => void }) {
  const detail = useNightCycle(cycleId);
  const cycle = detail.data?.cycle;

  return (
    <Sheet open onOpenChange={(open) => !open && onClose()}>
      <SheetContent className="w-full overflow-y-auto sm:max-w-2xl">
        <SheetHeader>
          <SheetTitle>Night of {cycle?.businessDate ?? "…"}</SheetTitle>
          <SheetDescription className="tabular">
            {cycle
              ? `Opened ${cycle.openedAt}${cycle.openedByName ? ` by ${cycle.openedByName}` : " automatically"} · ` +
                (cycle.closedAt ? `closed ${cycle.closedAt}${cycle.closedByName ? ` by ${cycle.closedByName}` : " automatically"}` : "still open")
              : "Loading"}
          </SheetDescription>
        </SheetHeader>
        <div className="space-y-6 px-4 pb-6">
          {detail.isPending && <Skeleton className="h-48" />}
          {detail.isError && <p className="text-sm text-destructive">{detail.error.message}</p>}
          {cycle && (
            <dl className="grid grid-cols-2 gap-2 text-sm sm:grid-cols-4">
              {([
                ["Restocked", cycle.totalRestockPaise],
                ["Dispensed", cycle.totalDispensedPaise],
                ["Returned", cycle.totalReturnedPaise],
                ["Discarded", cycle.totalDiscardedPaise],
              ] as const).map(([label, paise]) => (
                <div key={label} className="rounded-lg border p-2">
                  <dt className="text-xs text-muted-foreground">{label}</dt>
                  <dd className="tabular font-semibold">{formatMoney(paise)}</dd>
                </div>
              ))}
            </dl>
          )}
          {cycle?.notes && <p className="whitespace-pre-line text-sm text-muted-foreground">{cycle.notes}</p>}
          {detail.data && (
            <>
              <section className="space-y-2">
                <h3 className="text-sm font-semibold">Reconciliation</h3>
                <DiscrepancyTable lines={detail.data.lines} showDate={false} />
              </section>
              <section className="space-y-2">
                <h3 className="text-sm font-semibold">Movements</h3>
                <table className="w-full text-sm">
                  <thead className="text-left text-xs text-muted-foreground">
                    <tr>
                      <th className="py-1 font-medium">Time</th>
                      <th className="py-1 font-medium">Kind</th>
                      <th className="py-1 font-medium">Item / batch</th>
                      <th className="py-1 text-right font-medium">Qty</th>
                      <th className="py-1 text-right font-medium">Amount</th>
                    </tr>
                  </thead>
                  <tbody>
                    {detail.data.movements.map((m) => (
                      <tr key={m.id} className="border-t align-top">
                        <td className="tabular py-1.5">{timeOf(m.createdAt)}</td>
                        <td className="py-1.5">{KIND_LABEL[m.kind]}</td>
                        <td className="py-1.5">
                          {m.itemName}
                          <span className="block text-xs text-muted-foreground">
                            {[m.batchNo, m.visitId ? `Visit #${m.visitId}` : m.patientName, m.userName ?? "system", m.notes]
                              .filter(Boolean).join(" · ")}
                          </span>
                        </td>
                        <td className="tabular py-1.5 text-right">{m.qty}</td>
                        <td className="tabular py-1.5 text-right">{formatMoney(m.totalPaise)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </section>
            </>
          )}
        </div>
      </SheetContent>
    </Sheet>
  );
}
