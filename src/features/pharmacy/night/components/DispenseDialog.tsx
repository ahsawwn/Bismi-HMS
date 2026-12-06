import { useState } from "react";
import { toast } from "sonner";

import { SearchableSelect } from "@/features/pharmacy/trolley/components/SearchableSelect";
import { useTrolleyVisitOptions } from "@/features/pharmacy/trolley/hooks/useTrolley";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { formatMoney } from "@/shared/lib/utils";
import { useDispenseNight } from "../hooks/useNight";
import { WALK_IN_METHODS, type NightBatch, type NightItem } from "../schemas/nightSchema";

const AUTO = "auto";
const UNPAID = "unpaid";

/** One item per dispense: batch defaults to oldest expiry first; visit or walk-in. */
export function DispenseDialog({
  items, batches, initialItemId, onClose,
}: { items: NightItem[]; batches: NightBatch[]; initialItemId: number | null; onClose: () => void }) {
  const [itemId, setItemId] = useState<number | null>(initialItemId);
  const [batchId, setBatchId] = useState(AUTO);
  const [qty, setQty] = useState(1);
  const [walkIn, setWalkIn] = useState(false);
  const [visitId, setVisitId] = useState<number | null>(null);
  const [patientName, setPatientName] = useState("");
  const [method, setMethod] = useState<string>(UNPAID);
  const [error, setError] = useState<string | null>(null);
  const visits = useTrolleyVisitOptions(!walkIn);
  const dispense = useDispenseNight();

  const item = items.find((candidate) => candidate.id === itemId) ?? null;
  const usable = batches.filter((b) => b.nightItemId === itemId && !b.expired && b.qtyRemaining > 0);
  const chosen = usable.find((b) => String(b.id) === batchId) ?? null;
  const available = chosen ? chosen.qtyRemaining : usable.reduce((sum, b) => sum + b.qtyRemaining, 0);
  const methods = walkIn ? WALK_IN_METHODS : ([UNPAID, "cash"] as const);

  function submit() {
    if (!item) return setError("Pick an item");
    if (!Number.isInteger(qty) || qty < 1) return setError("Quantity must be at least 1");
    if (qty > available) return setError(`Only ${available} ${item.unit} available`);
    if (!walkIn && visitId === null) return setError("Pick the patient's visit, or switch to walk-in");
    if (walkIn && !patientName.trim()) return setError("Patient name is required for a walk-in");
    setError(null);
    dispense.mutate(
      {
        items: [{ nightItemId: item.id, qty, nightStockId: chosen?.id ?? null }],
        visitId: walkIn ? null : visitId,
        patientName: walkIn ? patientName.trim() : null,
        paymentMethod: method === UNPAID ? null : method,
        notes: null,
      },
      {
        onSuccess: (result) => {
          toast.success(walkIn
            ? `Dispensed — ${formatMoney(result.totalPaise)} recorded as income`
            : `Dispensed — ${formatMoney(result.totalPaise)} charged to the visit`);
          onClose();
        },
        onError: (failure) => toast.error(failure.message),
      },
    );
  }

  return (
    <Dialog open onOpenChange={(next) => !next && !dispense.isPending && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Dispense from night stock</DialogTitle>
          <DialogDescription>Expired batches are never dispensed; dispose of them from the stock table.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-4">
            <div className="grid gap-1.5">
              <Label htmlFor="night-item">Item</Label>
              <SearchableSelect
                id="night-item" value={itemId} placeholder="Search night items" emptyText="No item matches."
                onChange={(value) => { setItemId(value); setBatchId(AUTO); }}
                options={items.filter((i) => i.onHand > 0).map((i) => ({
                  value: i.id, label: i.name, hint: `${i.onHand} ${i.unit} · ${formatMoney(i.salePricePaise)}`,
                  keywords: i.genericName ?? "",
                }))}
              />
            </div>
            {item && (
              <div className="grid gap-4 sm:grid-cols-[1fr_8rem]">
                <div className="grid gap-1.5">
                  <Label htmlFor="night-batch">Batch</Label>
                  <Select value={batchId} onValueChange={setBatchId}>
                    <SelectTrigger id="night-batch"><SelectValue /></SelectTrigger>
                    <SelectContent>
                      <SelectItem value={AUTO}>Oldest expiry first (automatic)</SelectItem>
                      {usable.map((b) => (
                        <SelectItem key={b.id} value={String(b.id)}>
                          {b.batchNo} · exp {formatDisplayDate(b.expiryOn)} · {b.qtyRemaining} left
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="night-qty">Quantity</Label>
                  <Input id="night-qty" type="number" min={1} max={available} className="tabular"
                    value={qty} onChange={(e) => setQty(Number(e.target.value))} />
                </div>
              </div>
            )}
            <div className="flex items-center gap-2">
              <Checkbox id="night-walk-in" checked={walkIn}
                onCheckedChange={(checked) => { setWalkIn(checked === true); setMethod(checked === true ? "cash" : UNPAID); }} />
              <Label htmlFor="night-walk-in">Walk-in (no visit) — recorded as pharmacy income</Label>
            </div>
            {walkIn ? (
              <div className="grid gap-1.5">
                <Label htmlFor="night-patient">Patient name</Label>
                <Input id="night-patient" maxLength={100} value={patientName} onChange={(e) => setPatientName(e.target.value)} />
              </div>
            ) : (
              <div className="grid gap-1.5">
                <Label htmlFor="night-visit">Visit (billed as a pharmacy charge)</Label>
                <SearchableSelect
                  id="night-visit" value={visitId} onChange={setVisitId} loading={visits.isPending}
                  placeholder="Search open visits" emptyText="No open visit matches."
                  options={(visits.data ?? []).map((v) => ({
                    value: v.visitId, label: v.patientName, hint: `Visit #${v.visitId} · ${v.createdAt}`,
                    keywords: v.patientPhone ?? "",
                  }))}
                />
              </div>
            )}
            <div className="grid gap-1.5">
              <Label htmlFor="night-method">Payment</Label>
              <Select value={method} onValueChange={setMethod}>
                <SelectTrigger id="night-method" className="w-60"><SelectValue /></SelectTrigger>
                <SelectContent>
                  {methods.map((m) => (
                    <SelectItem key={m} value={m} className="capitalize">
                      {m === UNPAID ? "Add to bill (collect at desk)" : m === "cash" && !walkIn ? "Cash paid now" : m}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            {item && (
              <p className="tabular text-sm text-muted-foreground">
                Total {formatMoney(item.salePricePaise * (Number.isInteger(qty) && qty > 0 ? qty : 0))}
              </p>
            )}
            {error && <p role="alert" className="text-sm text-destructive">{error}</p>}
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={dispense.isPending}>Cancel</Button>
          <Button loading={dispense.isPending} onClick={submit}>Dispense</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
