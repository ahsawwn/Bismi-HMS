import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { useImportNightItems, useNightCandidates } from "../hooks/useNight";

/** Bulk-adds main items to the night list, best sellers of the last 30 days first. */
export function ImportFromMainDialog({ onClose }: { onClose: () => void }) {
  const candidates = useNightCandidates(true);
  const importItems = useImportNightItems();
  const [chosen, setChosen] = useState<Set<number>>(new Set());
  const [search, setSearch] = useState("");
  const rows = (candidates.data ?? []).filter((c) => c.name.toLowerCase().includes(search.trim().toLowerCase()));

  function toggle(id: number, on: boolean) {
    setChosen((current) => {
      const next = new Set(current);
      if (on) next.add(id);
      else next.delete(id);
      return next;
    });
  }

  function submit() {
    importItems.mutate([...chosen], {
      onSuccess: (added) => {
        toast.success(`Added ${added} item${added === 1 ? "" : "s"} to the night list (par 10, max 20)`);
        onClose();
      },
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <Dialog open onOpenChange={(next) => !next && !importItems.isPending && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Copy from main pharmacy</DialogTitle>
          <DialogDescription>
            Pick the items to keep at night. Name, form, unit and sale price are copied; adjust pars afterwards.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="flex items-center justify-between gap-2">
            <Input placeholder="Search…" value={search} onChange={(e) => setSearch(e.target.value)} className="max-w-xs" />
            <Button type="button" variant="ghost" size="sm" onClick={() => setChosen(new Set(rows.slice(0, 20).map((r) => r.pharmacyItemId)))}>
              Select top 20
            </Button>
          </div>
          {candidates.isPending && <Skeleton className="h-40" />}
          {candidates.isError && <p className="text-sm text-destructive">{candidates.error.message}</p>}
          {candidates.data?.length === 0 && <p className="text-sm text-muted-foreground">Every main item is already on the night list.</p>}
          <ul className="divide-y rounded-lg border">
            {rows.map((row) => (
              <li key={row.pharmacyItemId}>
                <label className="flex cursor-pointer items-center gap-3 px-3 py-2 text-sm">
                  <Checkbox checked={chosen.has(row.pharmacyItemId)} onCheckedChange={(c) => toggle(row.pharmacyItemId, c === true)} />
                  <span className="flex-1">
                    {row.name}
                    <span className="block text-xs text-muted-foreground">
                      {[row.form, row.strength].filter(Boolean).join(" · ") || row.unit}
                    </span>
                  </span>
                  <span className="tabular text-xs text-muted-foreground">
                    {row.sold30d} sold / 30d · {row.stockQty} in stock · {formatMoney(row.salePricePaise)}
                  </span>
                </label>
              </li>
            ))}
          </ul>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={importItems.isPending}>Cancel</Button>
          <Button loading={importItems.isPending} disabled={chosen.size === 0} onClick={submit}>
            Add {chosen.size || ""} item{chosen.size === 1 ? "" : "s"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
