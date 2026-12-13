import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Droplets } from "lucide-react";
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
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { FieldError } from "@/features/ipd/components/FormFields";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCreateIvRecording, useIvFluids } from "../hooks/useIv";
import {
  createIvRecordingSchema,
  type CreateIvRecordingInput,
  type IvAdditiveInput,
  type IvFluid,
} from "../schemas/ivSchema";
import { IvFluidOrderFields } from "./IvFluidOrderFields";
import { IvFluidPicker } from "./IvFluidPicker";

const emptyToNull = (value: string | null | undefined) => value?.trim() || null;

const emptyForm = (visitId: number): CreateIvRecordingInput => ({
  visitId,
  medicineName: "",
  dosage: null,
  frequency: null,
  reason: null,
  fluidId: null,
  volumeMl: null,
  rateMlHr: null,
  additives: [],
});

export function RecordIvDialog({
  visitId,
  patientName,
  open,
  onOpenChange,
}: {
  visitId: number;
  patientName: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const create = useCreateIvRecording();
  const fluids = useIvFluids();
  const [selectedFluid, setSelectedFluid] = useState<IvFluid | null>(null);
  const form = useForm<CreateIvRecordingInput>({
    resolver: zodResolver(createIvRecordingSchema),
    defaultValues: emptyForm(visitId),
  });

  useEffect(() => {
    if (open) {
      form.reset(emptyForm(visitId));
      setSelectedFluid(null);
    }
  }, [open, visitId, form]);

  const guard = useGuardedClose(form.formState.isDirty, () => onOpenChange(false));
  const addedAdditives = form.watch("additives");
  const volumeMl = form.watch("volumeMl");
  const rateMlHr = form.watch("rateMlHr");

  const selectFluid = (fluid: IvFluid) => {
    setSelectedFluid(fluid);
    form.setValue("fluidId", fluid.id, { shouldDirty: true });
    form.setValue("medicineName", `${fluid.name} (${fluid.shortName})`, { shouldDirty: true });
    form.setValue("volumeMl", fluid.defaultVolumeMl, { shouldDirty: true });
    form.setValue("rateMlHr", fluid.defaultRateMlHr, { shouldDirty: true });
  };

  const addAdditive = (additive: IvAdditiveInput) => {
    form.setValue("additives", [...form.getValues("additives"), additive], { shouldDirty: true });
  };
  const removeAdditive = (index: number) => {
    form.setValue(
      "additives",
      form.getValues("additives").filter((_, i) => i !== index),
      { shouldDirty: true },
    );
  };

  const onSubmit = form.handleSubmit((values) => {
    create.mutate(
      {
        ...values,
        medicineName: values.medicineName.trim(),
        dosage: emptyToNull(values.dosage),
        frequency: emptyToNull(values.frequency),
        reason: emptyToNull(values.reason),
      },
      {
        onSuccess: () => {
          toast.success("IV order recorded");
          onOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  return (
    <>
    <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
      <DialogContent size="sm" {...guard.contentProps}>
        <DialogHeader>
          <DialogTitle>Record IV order</DialogTitle>
          <DialogDescription>
            {patientName} · Visit #{visitId}. Pick a fluid for fast defaults, or type a free-text order.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit}>
          <DialogBody>
            <FormErrorBanner mutation={create} />
            <fieldset className="space-y-4" disabled={create.isPending || fluids.isPending}>
            <div className="space-y-1.5">
              <Label>IV fluid</Label>
              <IvFluidPicker value={selectedFluid} onSelect={selectFluid} />
            </div>
            {selectedFluid && (
              <IvFluidOrderFields
                control={form.control}
                fluid={selectedFluid}
                volumeMl={volumeMl}
                rateMlHr={rateMlHr}
                addedAdditives={addedAdditives}
                onAddAdditive={addAdditive}
                onRemoveAdditive={removeAdditive}
              />
            )}
            <div className="space-y-1.5">
              <Label htmlFor="iv-medicine">Medicine / order label</Label>
              <Input id="iv-medicine" placeholder="e.g. Normal saline" {...form.register("medicineName")} />
              <FieldError message={form.formState.errors.medicineName?.message} />
            </div>
            {!selectedFluid && (
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-1.5">
                  <Label htmlFor="iv-dosage">Dosage</Label>
                  <Controller
                    control={form.control}
                    name="dosage"
                    render={({ field }) => (
                      <Input id="iv-dosage" value={field.value ?? ""} onChange={(event) => field.onChange(event.target.value || null)} />
                    )}
                  />
                </div>
                <div className="space-y-1.5">
                  <Label htmlFor="iv-frequency">Frequency</Label>
                  <Controller
                    control={form.control}
                    name="frequency"
                    render={({ field }) => (
                      <Input id="iv-frequency" value={field.value ?? ""} onChange={(event) => field.onChange(event.target.value || null)} />
                    )}
                  />
                </div>
              </div>
            )}
            <div className="space-y-1.5">
              <Label htmlFor="iv-reason">Reason / indication</Label>
              <Controller
                control={form.control}
                name="reason"
                render={({ field }) => (
                  <Textarea id="iv-reason" rows={3} value={field.value ?? ""} onChange={(event) => field.onChange(event.target.value || null)} />
                )}
              />
              <FieldError message={form.formState.errors.reason?.message} />
            </div>
            </fieldset>
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={guard.requestClose} disabled={create.isPending}>
              Cancel
            </Button>
            <Button type="submit" loading={create.isPending}>
              <Droplets /> Record IV
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
    {guard.confirm}
    </>
  );
}
