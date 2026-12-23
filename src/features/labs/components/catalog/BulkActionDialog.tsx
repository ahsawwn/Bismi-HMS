import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { formatMoney } from "@/shared/lib/utils";
import { useBulkUpdateLabTests } from "../../hooks/useLabCatalog";
import { LAB_CATEGORIES } from "../../lib/lab-catalog";
import type { BulkLabTestUpdate } from "../../schemas/labSchema";

export type BulkAction = BulkLabTestUpdate["action"];

const TITLES: Record<BulkAction, string> = {
  set_price: "Set price",
  adjust_price: "Change price by percent",
  set_category: "Move to category",
  deactivate: "Deactivate tests",
  activate: "Activate tests",
  mark_in_house: "Mark as in-house",
  mark_external: "Mark as external (IDC)",
};

/** Confirms one bulk action with the number of tests it touches. */
export function BulkActionDialog({
  action,
  testIds,
  onClose,
  onDone,
}: {
  action: BulkAction;
  testIds: number[];
  onClose: () => void;
  onDone: () => void;
}) {
  const bulk = useBulkUpdateLabTests();
  const [price, setPrice] = useState(0);
  const [percent, setPercent] = useState("10");
  const [category, setCategory] = useState<string>(LAB_CATEGORIES[0]);
  const count = testIds.length;
  const noun = `${count} ${count === 1 ? "test" : "tests"}`;
  const pct = Number.parseInt(percent, 10);
  const question = {
    set_price: `Set the price of ${noun} to ${formatMoney(price)}?`,
    adjust_price: `${pct >= 0 ? "Increase" : "Decrease"} the price of ${noun} by ${Math.abs(pct || 0)}%? Prices round to whole rupees.`,
    set_category: `Move ${noun} to ${category}?`,
    deactivate: `Deactivate ${noun}? They disappear from new orders; old reports keep them.`,
    activate: `Make ${noun} available for new orders again?`,
    mark_in_house: `Mark ${noun} as performed in-house? This only changes the badge/filter — it does not hide or move the test.`,
    mark_external: `Mark ${noun} as performed at an external lab (IDC)? This only changes the badge/filter — it does not hide or move the test.`,
  }[action];
  const invalid = action === "adjust_price" && (!Number.isInteger(pct) || pct === 0 || pct < -90 || pct > 500);

  const submit = () =>
    bulk.mutate(
      { testIds, action, pricePaise: price, percent: pct, category },
      {
        onSuccess: (result) => {
          toast.success(`${result.updated} tests updated`);
          onDone();
        },
        onError: (error) => toast.error(error.message),
      },
    );

  return (
    <Dialog open onOpenChange={(open) => !open && !bulk.isPending && onClose()}>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>{TITLES[action]}</DialogTitle>
          <DialogDescription>{question}</DialogDescription>
        </DialogHeader>
        <DialogBody className="space-y-3">
          {action === "set_price" && (
            <div className="grid gap-1.5">
              <Label>New price</Label>
              <ControlledMoneyInput value={price} onChange={setPrice} />
            </div>
          )}
          {action === "adjust_price" && (
            <div className="grid gap-1.5">
              <Label htmlFor="bulk-percent">Percent (negative to reduce)</Label>
              <Input id="bulk-percent" inputMode="numeric" value={percent} onChange={(e) => setPercent(e.target.value)} />
            </div>
          )}
          {action === "set_category" && (
            <div className="grid gap-1.5">
              <Label>Category</Label>
              <Select value={category} onValueChange={setCategory}>
                <SelectTrigger><SelectValue /></SelectTrigger>
                <SelectContent>
                  {LAB_CATEGORIES.map((c) => <SelectItem key={c} value={c}>{c}</SelectItem>)}
                </SelectContent>
              </Select>
            </div>
          )}
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={bulk.isPending}>Cancel</Button>
          <Button
            variant={action === "deactivate" ? "destructive" : "default"}
            onClick={submit}
            disabled={invalid}
            loading={bulk.isPending}
          >
            Update {noun}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
