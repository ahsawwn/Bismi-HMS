import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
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
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { useCreateBed, useUpdateBed } from "../hooks/useIpd";
import {
  bedStatusSchema,
  updateBedSchema,
  type Bed,
  type BedStatus,
  type CreateBedInput,
  type UpdateBedInput,
  type Ward,
} from "../schemas/ipdSchema";
import { FieldError, NullableTextarea } from "./FormFields";

const EDITABLE_STATUSES: BedStatus[] = bedStatusSchema.options.filter((status) => status !== "occupied");

export function BedDialog({ bed, wards, open, onOpenChange }: {
  bed?: Bed;
  wards: Ward[];
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const isOpen = open ?? internalOpen;
  const setOpen = (next: boolean) => {
    setInternalOpen(next);
    onOpenChange?.(next);
  };
  const activeWards = wards.filter((ward) => ward.active);
  const defaults: UpdateBedInput = bed
    ? {
        wardId: bed.wardId,
        bedNumber: bed.bedNumber,
        status: bed.status,
        dailyRatePaise: bed.dailyRatePaise ?? 0,
        notes: bed.notes,
      }
    : {
        wardId: activeWards[0]?.id ?? 0,
        bedNumber: "",
        status: "available" as BedStatus,
        dailyRatePaise: 0,
        notes: null,
      };
  const form = useForm<UpdateBedInput>({
    resolver: zodResolver(updateBedSchema),
    defaultValues: defaults,
  });
  const create = useCreateBed();
  const update = useUpdateBed();

  useEffect(() => {
    form.reset(defaults);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [bed?.id, wards.length]);

  const onSubmit = form.handleSubmit((values) => {
    if (bed) {
      update.mutate(
        { id: bed.id, input: values },
        {
          onSuccess: () => { toast.success("Bed updated"); setOpen(false); },
          onError: (error) => toast.error(error.message),
        },
      );
    } else {
      create.mutate(values as CreateBedInput, {
        onSuccess: () => { toast.success("Bed added"); setOpen(false); },
        onError: (error) => toast.error(error.message),
      });
    }
  });

  const guard = useDirtyGuard(form, () => {
    setOpen(false);
    form.reset(defaults);
  });

  return (
    <>
      <Dialog
        open={isOpen}
        onOpenChange={(next) => (next ? setOpen(true) : guard.requestClose())}
      >
        {!bed && (
          <DialogTrigger asChild>
            <Button size="sm" disabled={activeWards.length === 0}><Plus /> Add bed</Button>
          </DialogTrigger>
        )}
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{bed ? "Edit bed" : "Add bed"}</DialogTitle>
            <DialogDescription>
              {bed ? "Change the ward, rate or maintenance state." : "Add a bed to an active ward."}
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[create, update]} />
              <div className="space-y-2">
                <Label htmlFor="bed-ward">Ward</Label>
                <Controller
                  control={form.control}
                  name="wardId"
                  render={({ field }) => (
                    <Select value={field.value ? String(field.value) : ""} onValueChange={(value) => field.onChange(Number(value))}>
                      <SelectTrigger id="bed-ward"><SelectValue placeholder="Select ward" /></SelectTrigger>
                      <SelectContent>
                        {activeWards.map((ward) => (
                          <SelectItem key={ward.id} value={String(ward.id)}>{ward.name}</SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="bed-number">Bed number</Label>
                <Input id="bed-number" placeholder="G-12" {...form.register("bedNumber")} />
                <FieldError message={form.formState.errors.bedNumber?.message} />
              </div>
              {bed && (
                <div className="space-y-2">
                  <Label htmlFor="bed-status">Status</Label>
                  <Controller
                    control={form.control}
                    name="status"
                    render={({ field }) => (
                      <Select
                        value={field.value}
                        onValueChange={(value) => field.onChange(value as BedStatus)}
                        disabled={bed?.status === "occupied"}
                      >
                        <SelectTrigger id="bed-status"><SelectValue /></SelectTrigger>
                        <SelectContent>
                          {EDITABLE_STATUSES.map((status) => (
                            <SelectItem key={status} value={status}>{status}</SelectItem>
                          ))}
                          {bed.status === "occupied" && (
                            <SelectItem value="occupied">occupied</SelectItem>
                          )}
                        </SelectContent>
                      </Select>
                    )}
                  />
                </div>
              )}
              <div className="space-y-2">
                <Label htmlFor="bed-rate">Daily rate (PKR)</Label>
                <MoneyInput id="bed-rate" {...form.register("dailyRatePaise", moneyInputOptions())} />
                <FieldError message={form.formState.errors.dailyRatePaise?.message} />
              </div>
              <NullableTextarea
                id="bed-notes"
                control={form.control}
                name="notes"
                label="Notes (optional)"
              />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={create.isPending || update.isPending}>
                {bed ? "Save bed" : "Add bed"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
