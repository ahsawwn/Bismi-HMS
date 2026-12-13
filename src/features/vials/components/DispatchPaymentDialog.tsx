import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { formatMoney } from "@/shared/lib/utils";
import type { ExternalDispatch } from "../api/vialApi";
import { usePayDispatch } from "../hooks/useVials";

/** The desk books the external lab's bill as a supplies expense on its own shift. */
export function DispatchPaymentDialog({ dispatch }: { dispatch: ExternalDispatch }) {
  const [open, setOpen] = useState(false);
  const [cost, setCost] = useState(dispatch.expectedCostPaise ?? 0);
  const [receipt, setReceipt] = useState("");
  const pay = usePayDispatch();

  function change(next: boolean) {
    setOpen(next);
    if (next) setCost(dispatch.expectedCostPaise ?? 0);
    else pay.reset();
  }

  function submit() {
    pay.mutate(
      { id: dispatch.id, costPaise: cost, receipt: receipt.trim() || null },
      {
        onSuccess: () => {
          toast.success("Expense recorded on your shift");
          setOpen(false);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open={open} onOpenChange={change}>
      <DialogTrigger asChild>
        <Button size="sm" variant="outline">Record bill</Button>
      </DialogTrigger>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>{dispatch.labName} bill · dispatch #{dispatch.id}</DialogTitle>
          <DialogDescription>
            Booked as a supplies expense on your shift. Patients' charges are collected separately.
          </DialogDescription>
        </DialogHeader>
        <DialogBody className="space-y-4">
          <FormErrorBanner mutation={pay} />
          <div className="flex flex-col gap-1.5">
            <FormLabel htmlFor="dispatch-cost" required>Amount paid</FormLabel>
            <ControlledMoneyInput id="dispatch-cost" value={cost} onChange={setCost} />
            {dispatch.expectedCostPaise ? (
              <p className="text-xs text-muted-foreground">
                Expected from test costs: {formatMoney(dispatch.expectedCostPaise)}
              </p>
            ) : null}
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="dispatch-receipt">Their receipt number (optional)</Label>
            <Input id="dispatch-receipt" maxLength={60} value={receipt} onChange={(event) => setReceipt(event.target.value)} />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => change(false)}>Cancel</Button>
          <Button type="button" onClick={submit} disabled={cost <= 0} loading={pay.isPending}>Record expense</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
