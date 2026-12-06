import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { useFieldArray, useForm } from "react-hook-form";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { toIsoDate } from "@/shared/components/ui/date-picker";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useReceiveUnits } from "../hooks/useBloodBank";
import { receiveUnitsSchema, type ReceiveUnitsInput } from "../schemas/bloodbankSchema";
import { ReceiveUnitRow } from "./ReceiveUnitRow";

const SOURCES = ["Aga Khan", "Indus", "Hussaini", "External donor"];
const blankUnit = (): ReceiveUnitsInput["units"][number] => ({
  bagNumber: "", bloodGroup: "O+", component: "prbc", collectedOn: toIsoDate(new Date()),
  expiryOn: null, costPaise: null, notes: "",
});

export function ReceiveUnitsDialog({ onClose }: { onClose: () => void }) {
  const { canViewBilling } = usePermissions();
  const receive = useReceiveUnits();
  const form = useForm<ReceiveUnitsInput>({
    resolver: zodResolver(receiveUnitsSchema),
    defaultValues: { sourceBloodBank: "", sourceRef: "", units: [blankUnit()] },
  });
  const units = useFieldArray({ control: form.control, name: "units" });
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const errors = form.formState.errors.units;

  const submit = form.handleSubmit((input) =>
    receive.mutate(input, {
      onSuccess: (saved) => { toast.success(`${saved.length} unit(s) received`); onClose(); },
      onError: (error) => toast.error(error.message),
    }),
  );

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="wizard" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Receive blood units</DialogTitle>
            <DialogDescription>From an external blood bank or a private donor. One row per bag, as labelled.</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody>
              <FormErrorBanner mutation={receive} />
              <div className="grid gap-3 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <Label htmlFor="blood-source">Source blood bank</Label>
                  <Input id="blood-source" list="blood-sources" {...form.register("sourceBloodBank")} />
                  <datalist id="blood-sources">{SOURCES.map((s) => <option key={s} value={s} />)}</datalist>
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="blood-ref">Supplier invoice / reference</Label>
                  <Input id="blood-ref" {...form.register("sourceRef")} />
                </div>
              </div>
              <div className="space-y-2">
                {units.fields.map((field, index) => (
                  <ReceiveUnitRow key={field.id} index={index} control={form.control} register={form.register}
                    showCost={canViewBilling} onRemove={units.fields.length > 1 ? () => units.remove(index) : undefined}
                    error={errors?.[index]?.bagNumber?.message ?? errors?.[index]?.collectedOn?.message} />
                ))}
              </div>
              <Button type="button" variant="outline" size="sm" onClick={() => units.append(blankUnit())}
                disabled={units.fields.length >= 100}>
                <Plus /> Add bag
              </Button>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={receive.isPending}>Receive {units.fields.length} unit(s)</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
